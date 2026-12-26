//! One short-lived Codex app server per attempt. It receives no environment
//! access. Only the dynamic tools below can reach an AWF workspace or Core.

use super::schema;

use crate::client::types::*;
use crate::{
    VERSION,
    node::{
        config::{Layout, Settings, codex_path},
        identity::Registration,
    },
    tools::Tools,
};
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::{collections::HashSet, path::Path, process::Stdio, time::Duration};
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    process::{Child, ChildStdin, ChildStdout, Command},
    time::timeout,
};

const OPENAI: &str = "openai";

struct Access {
    provider: &'static str,
    model: Option<String>,
    effort: Option<String>,
}

const ACCOUNT: Access = Access { provider: OPENAI, model: None, effort: None };

fn program(settings: &Settings, layout: &Layout, cwd: &Path) -> Result<Command> {
    let mut cmd = Command::new(settings.codex_executable()?);
    cmd.current_dir(cwd)
        .env_clear()
        .env("PATH", codex_path()?)
        .env("HOME", cwd)
        .env("CODEX_HOME", &layout.codex)
        .env("LANG", "C.UTF-8")
        .env("TMPDIR", cwd)
        .kill_on_drop(true)
        .stderr(Stdio::null());
    #[cfg(unix)]
    cmd.process_group(0);
    #[cfg(windows)]
    for key in ["SystemRoot", "LOCALAPPDATA", "USERPROFILE", "APPDATA", "TEMP", "TMP"] {
        if let Some(value) = std::env::var_os(key) {
            cmd.env(key, value);
        }
    }
    Ok(cmd)
}

fn version(output: &str) -> Result<&str> {
    let version = output.trim().strip_prefix("codex-cli ").context("Unknown Codex version")?;
    // The desktop app can ship a prerelease. Use the numeric core for the
    // minimum and report the full version when advertising capabilities.
    let core = version.split(['-', '+']).next().unwrap_or_default();
    let parts = core.split('.').map(str::parse::<u32>).collect::<Result<Vec<_>, _>>().context("Unknown Codex version")?;
    ensure!(matches!(parts.len(), 2 | 3), "Unknown Codex version");
    ensure!((parts[0], parts[1]) >= (0, 179), "Codex 0.179 or later with isolated dynamic tools is required");
    Ok(version)
}

async fn check_version(settings: &Settings, layout: &Layout, cwd: &Path) -> Result<String> {
    let output = program(settings, layout, cwd)?.arg("--version").output().await.context("Check AWF_CODEX_PROGRAM and PATH")?;
    ensure!(output.status.success(), "Could not run `codex --version`. Check AWF_CODEX_PROGRAM and PATH");
    Ok(version(std::str::from_utf8(&output.stdout)?)?.into())
}

/// Opens the sign-in of Codex itself. Its credential stays in the folder of this
/// node, apart from the personal Codex settings on this computer.
pub async fn sign_in(settings: &Settings, layout: &Layout, device: bool) -> Result<()> {
    timeout(Duration::from_secs(10), check_version(settings, layout, &layout.home)).await.context("Codex did not report its version")??;
    let mut cmd = Command::new(settings.codex_executable()?);
    cmd.current_dir(&layout.home).env("PATH", codex_path()?).env("CODEX_HOME", &layout.codex).arg("login");
    if device {
        cmd.arg("--device-auth");
    }
    let done = cmd.status().await.context("Install the Codex CLI first, or set AWF_CODEX_PROGRAM to it")?;
    ensure!(done.success(), "Codex did not complete the sign-in");
    Ok(())
}

pub async fn capability(settings: &Settings, layout: &Layout, _registration: Option<&Registration>) -> HarnessCapability {
    let mut result = HarnessCapability { harness: HarnessKind::Codex, ready: false, version: "unavailable".into(), models: Vec::new(), detail: None };
    let check = async {
        ensure!(!settings.without_codex, "Codex is disabled on this node");
        ensure!(layout.codex.is_dir(), "Create a dedicated Codex home and sign in there");
        let cwd = tempfile::tempdir_in(&layout.home)?;
        result.version = check_version(settings, layout, cwd.path()).await?;
        let access = ACCOUNT;
        if access.provider == OPENAI {
            let signed_in = program(settings, layout, cwd.path())?.args(["login", "status"]).stdout(Stdio::null()).status().await?;
            ensure!(signed_in.success(), "Sign in to Codex for this node with `awf-runtime login`");
        }
        let mut server = Server::start(settings, layout, &access)?;
        server.initialize().await?;
        server.account(settings.codex_account.as_deref()).await?;
        let offer = server.models().await?;
        let default = offer.iter().find(|m| m.is_default).context("Codex did not report a default model")?;
        server.thread(Some(&default.model)).await?;
        result.models = offer;
        Ok::<_, anyhow::Error>(())
    };
    match timeout(Duration::from_secs(30), check).await {
        Ok(Ok(())) => result.ready = true,
        Ok(Err(e)) => result.detail = Some(e.to_string()),
        Err(_) => result.detail = Some("Codex did not finish the sign-in, model and isolation checks".into()),
    }
    result
}

struct Server {
    provider: &'static str,
    #[cfg(unix)]
    _group: crate::sandbox::Group,
    _process: Child,
    input: ChildStdin,
    output: BufReader<ChildStdout>,
    _cwd: tempfile::TempDir,
}

impl Server {
    fn start(settings: &Settings, layout: &Layout, access: &Access) -> Result<Server> {
        // Never let a restored checkout supply project configuration or hooks.
        let cwd = tempfile::tempdir_in(&layout.home)?;
        let mut cmd = program(settings, layout, cwd.path())?;
        cmd.args(["app-server", "--stdio", "-c", "web_search=\"disabled\""]);
        for feature in ["apps", "plugins", "hooks", "shell_tool", "browser_use", "computer_use", "image_generation", "remote_plugin"] {
            cmd.args(["--disable", feature]);
        }
        let mut child = cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().context("start the Codex app server")?;
        let input = child.stdin.take().context("Codex input")?;
        let output = BufReader::new(child.stdout.take().context("Codex output")?);
        Ok(Server {
            provider: access.provider,
            #[cfg(unix)]
            _group: crate::sandbox::Group::of(&child),
            _process: child,
            input,
            output,
            _cwd: cwd,
        })
    }

    async fn send(&mut self, message: Value) -> Result<()> {
        let mut bytes = serde_json::to_vec(&message)?;
        bytes.push(b'\n');
        self.input.write_all(&bytes).await?;
        self.input.flush().await?;
        Ok(())
    }

    async fn next(&mut self) -> Result<Value> {
        let mut line = Vec::new();
        (&mut self.output).take(8 << 20).read_until(b'\n', &mut line).await?;
        ensure!(line.ends_with(b"\n"), "Codex closed the stream or exceeded the message limit");
        Ok(serde_json::from_slice(&line)?)
    }

    async fn request(&mut self, id: u64, method: &str, params: Value) -> Result<Value> {
        self.send(json!({"id":id,"method":method,"params":params})).await?;
        loop {
            let message = self.next().await?;
            if message.get("id").is_none() {
                continue;
            }
            ensure!(message["id"] == id && message.get("method").is_none(), "Unexpected Codex request during {method}");
            if let Some(error) = message.get("error") {
                bail!("Codex refused {method}: {}", error["message"].as_str().unwrap_or("unknown reason"));
            }
            return message.get("result").cloned().context("No result from Codex");
        }
    }

    async fn initialize(&mut self) -> Result<()> {
        self.request(1, "initialize", json!({"clientInfo":{"name":"awf808","version":VERSION},"capabilities":{"experimentalApi":true}})).await?;
        self.send(json!({"method":"initialized"})).await
    }

    async fn account(&mut self, account: Option<&str>) -> Result<()> {
        if self.provider != OPENAI {
            return Ok(());
        }
        let read = self.request(2, "account/read", json!({"refreshToken":false})).await?;
        let signed_in = &read["account"];
        ensure!(matches!(signed_in["type"].as_str(), Some("chatgpt" | "apiKey")), "No supported Codex account is signed in");
        if let Some(expected) = account {
            ensure!(signed_in["email"].as_str() == Some(expected), "The signed-in Codex account differs from AWF_CODEX_ACCOUNT");
        }
        Ok(())
    }

    async fn models(&mut self) -> Result<Vec<ModelCapability>> {
        let mut models = Vec::new();
        let mut cursor = Value::Null;
        for id in 10..=25 {
            let page = self.request(id, "model/list", json!({"modelProvider":"openai","limit":100,"cursor":cursor})).await?;
            for entry in page["data"].as_array().context("Missing Codex model list")? {
                let efforts = entry["supportedReasoningEfforts"]
                    .as_array()
                    .context("Missing reasoning efforts")?
                    .iter()
                    .filter_map(|e| e["reasoningEffort"].as_str().map(str::to_owned))
                    .collect();
                models.push(ModelCapability {
                    model: entry["model"].as_str().context("Unnamed Codex model")?.to_owned(),
                    is_default: entry["isDefault"] == true,
                    efforts,
                });
            }
            cursor = page["nextCursor"].clone();
            if cursor.is_null() {
                return Ok(models);
            }
        }
        bail!("Codex did not finish listing the available models")
    }

    async fn thread(&mut self, model: Option<&str>) -> Result<Value> {
        let thread = self
            .request(
                3,
                "thread/start",
                json!({
                    "isolatedDynamicTools":true,"ephemeral":true,"environments":[], "sandbox":"read-only","approvalPolicy":"never",
                    "modelProvider":self.provider,"allowProviderModelFallback":false,"model":model,
                    "baseInstructions":"You act through the AWF808 tools supplied for this task.",
                    "developerInstructions":include_str!("../instructions.md"),"dynamicTools":*schema::DEFINITIONS
                }),
            )
            .await?;
        verify(&thread, self.provider, model)?;
        Ok(thread)
    }
}

/// No task text leaves the node until the server confirms the requested boundary.
fn verify(thread: &Value, provider: &str, model: Option<&str>) -> Result<()> {
    ensure!(
        thread["isolatedDynamicTools"] == true
            && thread["sandbox"]["type"] == "readOnly"
            && thread["sandbox"]["networkAccess"] == false
            && thread["approvalPolicy"] == "never"
            && thread["instructionSources"] == json!([]),
        "Codex did not confirm isolated dynamic tools"
    );
    let selected = thread["model"].as_str().context("Codex did not name the model")?;
    ensure!(thread["modelProvider"] == provider && model.is_none_or(|m| m == selected), "Codex selected another provider or model");
    Ok(())
}

pub(crate) async fn run(tools: &Tools<'_>, context: &Value, task: &Value, end: &mut EndSession) -> Result<()> {
    let settings = &tools.host.settings;
    let access = ACCOUNT;
    let mut server = Server::start(settings, &tools.host.layout, &access)?;
    let thread = timeout(Duration::from_secs(45), async {
        server.initialize().await?;
        server.account(settings.codex_account.as_deref()).await?;
        let model = tools
            .host
            .codex
            .models
            .iter()
            .find(|entry| {
                access.model.as_deref().or(tools.launch.model.as_deref()).map_or(entry.is_default, |name| name == entry.model)
                    && tools.launch.reasoning_effort.as_ref().is_none_or(|effort| entry.efforts.contains(effort))
            })
            .context("This node cannot use the requested model and reasoning effort")?;
        server.thread(Some(&model.model)).await
    })
    .await??;
    end.model = thread["model"].as_str().map(str::to_owned);
    let id = thread["thread"]["id"].as_str().context("Codex did not open a thread")?;
    let text = json!({"context":context,"occurrence":task}).to_string();
    let turn = server
        .request(
            4,
            "turn/start",
            json!({"threadId":id,"effort":tools.launch.reasoning_effort.as_deref().or(access.effort.as_deref()),"environments":[],
        "input":[{"type":"text","text":text}]}),
        )
        .await?;
    let turn_id = turn["turn"]["id"].as_str().context("Codex did not start a turn")?;
    let mut calls = HashSet::new();
    loop {
        let message = server.next().await?;
        let params = &message["params"];
        let method = message["method"].as_str().unwrap_or_default();
        match method {
            "item/tool/call" => {
                ensure!(params["threadId"] == id && params["turnId"] == turn_id, "Codex used a tool from another turn");
                let call = params["callId"].as_str().context("A tool call needs an identity")?;
                ensure!(calls.len() < 256 && calls.insert(call.to_owned()), "Too many calls or a repeated Codex call");
                let name = params["tool"].as_str().context("Missing tool name")?;
                let result = tools.call(name, params["arguments"].clone()).await;
                let success = result.is_ok();
                let text = match result {
                    Ok(value) => value.to_string(),
                    Err(error) => format!("{error:#}"),
                };
                let text =
                    if text.len() <= 512 << 10 { text } else { "The result is too large. Read a smaller page or give a workspace path.".into() };
                server.send(json!({"id":message["id"],"result":{"success":success,"contentItems":[{"type":"inputText","text":text}]}})).await?;
                if tools.current().is_err() {
                    return Ok(());
                }
            }
            "thread/tokenUsage/updated" if params["threadId"] == id => end.usage = Some(params["tokenUsage"]["total"].clone()),
            "model/rerouted" => bail!("The selected model changed during the attempt"),
            "error" if params["threadId"] == id && params["turnId"] == turn_id => {
                // Keep provider details on the node. The board needs only the
                // fact of an interruption, never a transcript or service URL.
                record_error(tools.trace, &params["error"]);
                ensure!(params["willRetry"] == true, "Codex could not run this turn. See the node's private diagnostics");
            }
            "turn/completed" if params["threadId"] == id && params["turn"]["id"] == turn_id => {
                if !params["turn"]["error"].is_null() {
                    record_error(tools.trace, &params["turn"]["error"]);
                }
                bail!("Codex ended its turn without a terminal tool result")
            }
            _ if message.get("id").is_some() => bail!("Unexpected request from Codex: {method}"),
            _ => {}
        }
    }
}

fn record_error(trace: &crate::telemetry::Trace, error: &Value) {
    let message: String = error["message"].as_str().unwrap_or_default().chars().take(1024).collect();
    trace.note("codex_error", json!({"category":error["codexErrorInfo"],"message":message}));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_known_compatible_codex_versions_can_sign_in() {
        for value in ["0.179", "0.179.0", "0.180.0-alpha.5.1", "0.180.0-beta.1", "0.181.2+build.4", "1.0.0"] {
            assert_eq!(version(&format!("codex-cli {value}\n")).unwrap(), value);
        }
        for value in ["codex-cli 0.178.9", "codex-cli 0.178.9-alpha.1", "codex-cli 0.179.beta", "codex-cli 1", "codex-cli x.179", "other 1.0.0"] {
            assert!(version(value).is_err(), "{value}");
        }
    }

    #[tokio::test]
    #[ignore = "Requires an installed Codex CLI. No credentials, task or turn."]
    async fn installed_codex_confirms_the_complete_tool_surface() {
        use clap::Parser;
        #[derive(Parser)]
        struct Options {
            #[command(flatten)]
            settings: Settings,
        }
        let home = tempfile::tempdir().unwrap();
        let mut settings = Options::parse_from(["check"]).settings;
        settings.home = Some(home.path().join("node"));
        settings.codex_home = None;
        let layout = settings.layout().unwrap();
        let mut server = Server::start(&settings, &layout, &ACCOUNT).unwrap();
        timeout(Duration::from_secs(30), async {
            server.initialize().await.unwrap();
            let models = server.models().await.unwrap();
            let model = models.iter().find(|m| m.is_default).unwrap();
            server.thread(Some(&model.model)).await.unwrap();
        })
        .await
        .unwrap();
    }

    #[test]
    fn no_task_is_sent_without_positive_isolation_and_model_confirmation() {
        let thread = json!({"isolatedDynamicTools":true,"sandbox":{"type":"readOnly","networkAccess":false},"approvalPolicy":"never",
            "instructionSources":[],"model":"sample","modelProvider":"openai"});
        verify(&thread, "openai", Some("sample")).unwrap();
        assert!(verify(&thread, "openai", Some("other")).is_err());
        assert!(verify(&thread, "awf808", Some("sample")).is_err());
        for key in ["isolatedDynamicTools", "sandbox", "approvalPolicy", "instructionSources", "modelProvider", "model"] {
            let mut broken = thread.clone();
            broken.as_object_mut().unwrap().remove(key);
            assert!(verify(&broken, "openai", None).is_err());
        }
    }
}
