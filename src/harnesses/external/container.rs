//! One pinned, disposable model client per step. No checkout, attempt files,
//! Docker socket, shared provider home or Core environment enter the container.

use super::{Action, DEFINITIONS, INSTRUCTIONS, MAX_INPUT, MAX_OUTPUT, Profile, cli};
use crate::{client::types::HarnessKind, node::config::codex_path};
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::{process::Stdio, time::Duration};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    process::Command,
    time::timeout,
};

pub(super) struct Container {
    harness: HarnessKind,
    image: String,
    network: String,
    key_env: String,
    key: String,
}

fn docker() -> Result<Command> {
    let mut cmd = Command::new("docker");
    cmd.env_clear()
        .env("PATH", codex_path()?)
        .env("HOME", "/nonexistent")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    #[cfg(unix)]
    cmd.process_group(0);
    if let Ok(host) = std::env::var("DOCKER_HOST") {
        ensure!(host.starts_with("unix:///"), "Use a local Docker socket");
        cmd.env("DOCKER_HOST", host);
    }
    Ok(cmd)
}

// Killing the Docker CLI alone need not stop an attached container. --rm
// handles normal exits. A cancelled future also stops the specific container.
struct Pending(Option<String>);

impl Drop for Pending {
    fn drop(&mut self) {
        if let Some(name) = self.0.take()
            && let Ok(mut cmd) = docker()
        {
            cmd.args(["rm", "--force", &name]).stdout(Stdio::null());
            std::thread::spawn(move || {
                let _ = cmd.as_std_mut().status();
            });
        }
    }
}

async fn output(mut cmd: Command, input: Option<&str>) -> Result<String> {
    if input.is_some() {
        cmd.stdin(Stdio::piped());
    }
    let mut child = cmd.spawn().context("Install Docker on this node and check PATH")?;
    #[cfg(unix)]
    let _group = crate::sandbox::Group::of(&child);
    let stdin = child.stdin.take();
    let stdout = child.stdout.take().context("Missing client output")?;
    let write = async {
        if let (Some(text), Some(mut pipe)) = (input, stdin) {
            pipe.write_all(text.as_bytes()).await?;
        }
        Ok::<_, anyhow::Error>(())
    };
    let read = async {
        let mut bytes = Vec::new();
        stdout.take((MAX_OUTPUT + 1) as u64).read_to_end(&mut bytes).await?;
        ensure!(bytes.len() <= MAX_OUTPUT, "Harness output too large");
        String::from_utf8(bytes).context("Expected UTF-8 client output")
    };
    let (_, text, status) = tokio::try_join!(write, read, async { Ok::<_, anyhow::Error>(child.wait().await?) })?;
    ensure!(status.success(), "Harness command failed. Check the local image, client, network and account");
    Ok(text)
}

fn valid_name(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 255
        && value.as_bytes()[0].is_ascii_alphanumeric()
        && value.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
}

fn credential(kind: HarnessKind, name: &str) -> bool {
    match kind {
        HarnessKind::ClaudeCode => name == "ANTHROPIC_API_KEY",
        HarnessKind::Antigravity => name == "GEMINI_API_KEY",
        HarnessKind::GithubCopilot => name == "COPILOT_GITHUB_TOKEN",
        HarnessKind::Cursor => name == "CURSOR_API_KEY",
        HarnessKind::Hermes | HarnessKind::Opencode | HarnessKind::Openclaw | HarnessKind::Pi => {
            matches!(
                name,
                "OPENAI_API_KEY"
                    | "ANTHROPIC_API_KEY"
                    | "GEMINI_API_KEY"
                    | "GOOGLE_API_KEY"
                    | "OPENROUTER_API_KEY"
                    | "MISTRAL_API_KEY"
                    | "GROQ_API_KEY"
                    | "DEEPSEEK_API_KEY"
                    | "XAI_API_KEY"
                    | "OPENCODE_API_KEY"
            )
        }
        _ => false,
    }
}

impl Container {
    pub(super) async fn prepare(p: &Profile, key: &str) -> Result<(Self, String)> {
        let image = p.image.as_deref().context("Missing local image")?;
        let network = p.network.as_deref().context("Missing network")?;
        let key_env = p.key_env.as_deref().context("Missing credential variable")?;
        ensure!(credential(p.harness, key_env), "Unsupported credential variable for {}", p.harness);
        ensure!(valid_name(network) && !matches!(network, "host" | "bridge" | "default"), "Use a dedicated provider network or none");
        ensure!(
            image.len() <= 255
                && image.as_bytes().first().is_some_and(u8::is_ascii_alphanumeric)
                && image.bytes().all(|b| b.is_ascii_alphanumeric() || b".:_/@-".contains(&b)),
            "Invalid local image name"
        );
        if network != "none" {
            let mut cmd = docker()?;
            cmd.args(["network", "inspect", "--format", "{{.Name}} {{.Driver}}", network]);
            ensure!(output(cmd, None).await?.trim() == format!("{network} bridge"), "Use a dedicated bridge with provider-only egress");
        }
        let mut cmd = docker()?;
        cmd.args(["image", "inspect", "--format", "{{.Id}}", image]);
        let image = output(cmd, None).await?;
        let image = image.trim();
        ensure!(
            image.strip_prefix("sha256:").is_some_and(|id| id.len() == 64 && id.bytes().all(|b| b.is_ascii_hexdigit())),
            "Missing local image digest"
        );
        let client = Self { harness: p.harness, image: image.into(), network: network.into(), key_env: key_env.into(), key: key.into() };
        let program = match p.harness {
            HarnessKind::ClaudeCode => "claude",
            HarnessKind::Opencode => "opencode",
            HarnessKind::Antigravity => "agy",
            HarnessKind::GithubCopilot => "copilot",
            HarnessKind::Cursor => "cursor-agent",
            HarnessKind::Pi => "pi",
            HarnessKind::Hermes => "hermes",
            HarnessKind::Openclaw => "openclaw",
            _ => bail!("Unsupported container harness"),
        };
        let version = client.invoke(&[program.to_owned(), "--version".to_owned()], None).await?;
        let version = version
            .split_whitespace()
            .find(|t| {
                (2..=100).contains(&t.len())
                    && t.bytes().any(|b| b.is_ascii_digit())
                    && t.bytes().all(|b| b.is_ascii_alphanumeric() || b".+-_".contains(&b))
            })
            .context("The harness did not return a version")?
            .trim_end_matches('.')
            .to_owned();
        Ok((client, version))
    }

    async fn invoke(&self, argv: &[String], input: Option<&str>) -> Result<String> {
        let name = format!("awf-harness-{}", uuid::Uuid::new_v4());
        let mut cmd = docker()?;
        cmd.args([
            "run",
            "--rm",
            "--name",
            &name,
            "--pull=never",
            "--interactive",
            "--init",
            "--read-only",
            "--cap-drop=ALL",
            "--security-opt=no-new-privileges",
            "--log-driver=none",
            "--pids-limit=128",
            "--memory=2g",
            "--user=10001:10001",
            "--tmpfs=/tmp:rw,nosuid,nodev,size=768m,mode=1777",
            "--workdir=/tmp",
            "--env=HOME=/tmp",
            "--network",
            if input.is_some() { &self.network } else { "none" },
        ]);
        if input.is_some() {
            // Only the name is passed on the command line. No credentials at preflight.
            cmd.env(&self.key_env, &self.key).args(["--env", &self.key_env]);
            for (key, value) in cli::environment(self.harness) {
                cmd.arg("--env").arg(format!("{key}={value}"));
            }
        }
        let (program, args) = argv.split_first().context("Missing harness program")?;
        cmd.args(["--entrypoint", program, &self.image]).args(args);
        let mut pending = Pending(Some(name));
        // A cold OpenClaw process can spend over two minutes loading its
        // dependencies. The session deadline and loss of claim still cancel it.
        let seconds = if self.harness == HarnessKind::Openclaw { 300 } else { 120 };
        let result = timeout(Duration::from_secs(seconds), output(cmd, input)).await.context("Harness step timed out")??;
        pending.0 = None;
        Ok(result)
    }

    pub(super) async fn next(&self, model: &str, conversation: &Value) -> Result<Action> {
        let prompt = json!({
            "instructions":INSTRUCTIONS,
            "response_format":"Return only a single JSON object with tool (a listed AWF tool name) and arguments (an object). No markdown or native actions. Use the observations from prior calls.",
            "tools":*DEFINITIONS,
            "session":conversation,
        }).to_string();
        ensure!(prompt.len() <= MAX_INPUT, "Harness request too large");
        let (argv, input) = cli::request(self.harness, model, &prompt)?;
        let stdout = self.invoke(&argv, Some(&input)).await?;
        Action::parse(&cli::response(self.harness, model, &stdout)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn configuration_cannot_supply_command_flags_or_runtime_settings() {
        for bad in ["", "--privileged", "container:another", "hello world", "/var/run/docker.sock"] {
            assert!(!valid_name(bad));
        }
        assert!(credential(HarnessKind::GithubCopilot, "COPILOT_GITHUB_TOKEN"));
        for name in ["HOME", "AWF_RUNTIME_HOME", "PATH", "DOCKER_HOST", "CURSOR_API_KEY"] {
            assert!(!credential(HarnessKind::ClaudeCode, name));
        }
    }
}
