//! One fresh, non-interactive model turn. The command line contains only fixed
//! options and the configured model. Task data travels exclusively over stdin.

use crate::client::types::HarnessKind::{self, *};
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Map, Value, json};

// Hermes CLI's one-shot mode takes its prompt in argv and auto-approves tools.
// Use the installed Python API instead. Check the effective tool list before
// sending any input, including tools a plugin might have injected.
const HERMES: &str = r#"
import contextlib, os, sys
with contextlib.redirect_stdout(sys.stderr):
    from run_agent import AIAgent
    provider, model = sys.argv[1].split("/", 1)
    # Hermes' implicit provider router only recognizes OpenAI via Codex OAuth.
    options = {}
    if provider == "openai":
        options = dict(api_key=os.environ["OPENAI_API_KEY"], base_url="https://api.openai.com/v1")
    agent = AIAgent(provider=provider, model=model, enabled_toolsets=[], max_iterations=1,
                    skip_context_files=True, skip_memory=True, quiet_mode=True, **options)
    try:
        if agent.tools or agent.model != model:
            sys.exit(1)
        result = agent.run_conversation(sys.stdin.read())
        if not result.get("completed") or result.get("error") or agent.model != model:
            sys.exit(1)
        if any(m.get("tool_calls") for m in result.get("messages", [])):
            sys.exit(1)
    finally:
        agent.close()
print(result["final_response"])
"#;

const AGY: &str = r#"{"modelProvider":"gemini","toolPermission":"strict","permissions":{"deny":["command(*)","unsandboxed(*)","mcp(*)","read_url(*)","execute_url(*)","read_file(*)","write_file(*)"]}}"#;
const OPENCLAW: &str = r#"{"tools":{"deny":["*"],"toolSearch":false},"agents":{"defaults":{"contextInjection":"never"}}}"#;
const OPENCODE: &str =
    r#"{"permission":{"*":"deny"},"agent":{"title":{"disable":true},"summary":{"disable":true}},"share":"disabled","autoupdate":false}"#;

pub(super) fn environment(kind: HarnessKind) -> Vec<(&'static str, String)> {
    match kind {
        ClaudeCode => vec![("CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC", "1".into())],
        Opencode => vec![("OPENCODE_CONFIG_CONTENT", OPENCODE.into()), ("OPENCODE_DISABLE_DEFAULT_PLUGINS", "1".into())],
        Hermes => vec![("HERMES_SAFE_MODE", "1".into()), ("HERMES_IGNORE_RULES", "1".into()), ("HERMES_IGNORE_USER_CONFIG", "1".into())],
        _ => vec![],
    }
}

pub(super) fn request(kind: HarnessKind, model: &str, prompt: &str) -> Result<(Vec<String>, String)> {
    let args: &[&str] = match kind {
        ClaudeCode => &[
            "claude",
            "-p",
            "--bare",
            "--restricted",
            "--tools",
            "",
            "--disable-slash-commands",
            "--strict-mcp-config",
            "--no-session-persistence",
            "--output-format",
            "json",
            "--model",
            model,
        ],
        Opencode => &["opencode", "run", "--pure", "--format", "json", "--model", model],
        Antigravity => &[
            "agy",
            "--no-server",
            "--disable-slash-commands",
            "--settings",
            AGY,
            "--input-format",
            "stream-json",
            "--output-format",
            "stream-json",
            "--model",
            model,
        ],
        // Only expose the question tool and then disable prompting.
        GithubCopilot => &[
            "copilot",
            "--available-tools=ask_user",
            "--no-ask-user",
            "--disable-builtin-mcps",
            "--disable-mcp-server",
            "computer-use",
            "--no-custom-instructions",
            "--no-auto-update",
            "--sync-session=off",
            "--silent",
            "--stream",
            "off",
            "--model",
            model,
        ],
        Cursor => &["cursor-agent", "--print", "--mode", "ask", "--output-format", "stream-json", "--model", model],
        Pi => &[
            "pi",
            "--print",
            "--no-session",
            "--no-tools",
            "--no-mcp",
            "--no-extensions",
            "--no-skills",
            "--no-context-files",
            "--no-prompt-templates",
            "--no-approve",
            "--model",
            model,
        ],
        Hermes => {
            ensure!(model.split_once('/').is_some_and(|(p, m)| !p.is_empty() && !m.is_empty()), "Hermes needs provider/model");
            &["python3", "-I", "-c", HERMES, model]
        }
        Openclaw => &[
            "openclaw",
            "agent",
            "exec",
            "--isolated",
            "--message-file",
            "-",
            "--code-mode",
            "direct",
            "--config-override",
            OPENCLAW,
            "--json",
            "--model",
            model,
        ],
        _ => bail!("A built-in worker does not use a CLI adapter"),
    };
    let stdin = if kind == Antigravity { format!("{}\n", json!({"event":"user","message":{"content":prompt}})) } else { prompt.to_owned() };
    Ok((args.iter().map(|arg| (*arg).to_owned()).collect(), stdin))
}

const INVALID: &str = "Expected one successful, tool-free harness response";

fn parse<T: DeserializeOwned>(text: &str) -> Result<T> {
    serde_json::from_str(text).map_err(|_| anyhow::anyhow!(INVALID))
}

#[derive(Deserialize)]
struct Output {
    #[serde(rename = "type")]
    kind: String,
    subtype: Option<String>,
    is_error: bool,
    result: String,
    model: Option<String>,
    #[serde(default, rename = "modelUsage")]
    usage: Map<String, Value>,
    num_turns: Option<u32>,
    #[serde(default)]
    permission_denials: Vec<Value>,
}

impl Output {
    fn checked(self, model: &str) -> Result<String> {
        ensure!(
            self.kind == "result"
                && !self.is_error
                && self.subtype.as_deref().is_none_or(|s| s == "success")
                && self.model.as_deref().is_none_or(|m| m == model)
                && self.usage.keys().all(|m| m == model)
                && self.permission_denials.is_empty()
                && self.num_turns.is_none_or(|n| n == 1),
            INVALID
        );
        Ok(self.result)
    }
}

#[derive(Deserialize)]
struct ClawResult {
    ok: bool,
    status: String,
    #[serde(rename = "final")]
    answer: String,
    provider: Option<String>,
    model: Option<String>,
    #[serde(rename = "toolSummary")]
    tools: Option<Calls>,
    #[serde(rename = "bridgeCalls", default)]
    bridge: Map<String, Value>,
    #[serde(rename = "assistantTurns")]
    turns: Option<u32>,
    #[serde(rename = "codeModeEngaged", default)]
    code: bool,
}

#[derive(Deserialize)]
struct Calls {
    calls: u64,
}

fn stream(kind: HarnessKind, model: &str, stdout: &str) -> Result<String> {
    let mut answer = None;
    for line in stdout.lines().filter(|line| !line.trim().is_empty()) {
        let event: Value = parse(line)?;
        let tag = if kind == Antigravity { "event" } else { "type" };
        let text = match (kind, event[tag].as_str().context(INVALID)?) {
            (Opencode, "step_start") if answer.is_none() => continue,
            (Opencode, "step_finish") if matches!(event["part"]["reason"].as_str(), Some("stop" | "end_turn")) => continue,
            (Opencode, "text") => event["part"]["text"].as_str().context(INVALID)?.to_owned(),
            (Antigravity, "init") if answer.is_none() => {
                ensure!(event["init"]["model"].as_str().is_none_or(|m| m == model), INVALID);
                continue;
            }
            (Antigravity, "step_update") if answer.is_none() => {
                let step = &event["step_update"];
                ensure!(
                    matches!(step["step_type"].as_str(), Some("user_input" | "agent_response" | "checkpoint"))
                        && step["tool_name"].is_null()
                        && step["tool_info"].is_null()
                        && step["subagent_info"].is_null(),
                    INVALID
                );
                continue;
            }
            (Antigravity, "result") => {
                let result = &event["result"];
                ensure!(result["status"] == "SUCCESS" && result["error"].is_null(), INVALID);
                result["response"].as_str().context(INVALID)?.to_owned()
            }
            (Cursor, "system") if event["subtype"] == "init" && answer.is_none() => {
                ensure!(event["model"].as_str().is_none_or(|m| m == model), INVALID);
                continue;
            }
            (Cursor, "user" | "assistant" | "thinking") if answer.is_none() => continue,
            (Cursor, "result") => parse::<Output>(line)?.checked(model)?,
            _ => bail!(INVALID),
        };
        ensure!(answer.replace(text).is_none(), INVALID);
    }
    answer.context(INVALID)
}

pub(super) fn response(kind: HarnessKind, model: &str, stdout: &str) -> Result<String> {
    let answer = match kind {
        ClaudeCode => parse::<Output>(stdout)?.checked(model)?,
        Cursor | Opencode | Antigravity => stream(kind, model, stdout)?,
        GithubCopilot | Pi | Hermes => stdout.to_owned(),
        Openclaw => {
            let reply: ClawResult = parse(stdout)?;
            ensure!(
                reply.ok
                    && reply.status == "ok"
                    && !reply.code
                    && reply.turns.is_none_or(|n| n == 1)
                    && reply.tools.is_none_or(|t| t.calls == 0)
                    && reply.bridge.values().all(|count| count == 0),
                INVALID
            );
            if let Some(actual) = reply.model {
                let name = reply.provider.map_or_else(|| actual.clone(), |provider| format!("{provider}/{actual}"));
                ensure!(model == name, INVALID);
            }
            reply.answer
        }
        _ => bail!("A built-in worker does not use a CLI adapter"),
    };
    ensure!(!answer.trim().is_empty(), INVALID);
    Ok(answer)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MODEL: &str = "openai/fixture";
    const ACTION: &str = r#"{"tool":"update_task","arguments":{"change":"done"}}"#;

    #[test]
    fn task_data_never_enters_argv_or_environment() {
        let prompt = "{\"content\":\"--continue\\n$(date)\"}";
        for kind in [ClaudeCode, Opencode, Antigravity, GithubCopilot, Cursor, Pi, Hermes, Openclaw] {
            let (args, stdin) = request(kind, MODEL, prompt).unwrap();
            assert!(args.iter().any(|a| a == MODEL));
            assert!(!args.iter().any(|a| a.contains("$(date)")));
            assert!(!environment(kind).iter().any(|(_, value)| value.contains("$(date)")));
            if kind == Antigravity {
                assert_eq!(parse::<Value>(&stdin).unwrap(), json!({"event":"user","message":{"content":prompt}}));
            } else {
                assert_eq!(stdin, prompt);
            }
        }
        assert!(request(Codex, MODEL, prompt).is_err());
        assert!(request(Hermes, "unqualified", prompt).is_err());
    }

    #[test]
    fn each_protocol_yields_one_assistant_response() {
        let result = json!({"type":"result","subtype":"success","is_error":false,"result":ACTION}).to_string();
        let cursor = format!("{}\n{result}", json!({"type":"system","subtype":"init","model":MODEL}));
        let agy = format!(
            "{}\n{}",
            json!({"event":"init","init":{"model":MODEL}}),
            json!({"event":"result","result":{"status":"SUCCESS","response":ACTION}})
        );
        let open = format!(
            "{}\n{}\n{}",
            json!({"type":"step_start"}),
            json!({"type":"text","part":{"text":ACTION}}),
            json!({"type":"step_finish","part":{"reason":"stop"}})
        );
        let claw = json!({"ok":true,"status":"ok","model":"fixture","provider":"openai","final":ACTION,"toolSummary":{"calls":0}}).to_string();
        for (kind, text) in [(ClaudeCode, result), (Cursor, cursor), (Opencode, open), (Antigravity, agy), (Openclaw, claw)] {
            assert_eq!(response(kind, MODEL, &text).unwrap(), ACTION);
            assert!(response(kind, MODEL, &format!("{text}\n{text}")).is_err());
        }
        for kind in [GithubCopilot, Pi, Hermes] {
            assert_eq!(response(kind, MODEL, ACTION).unwrap(), ACTION);
        }
    }

    #[test]
    fn errors_tool_activity_and_model_changes_are_rejected_without_vendor_text() {
        for (kind, event) in [
            (ClaudeCode, json!({"type":"result","is_error":true,"result":"private"})),
            (ClaudeCode, json!({"type":"result","is_error":false,"modelUsage":{"other":{}},"result":"private"})),
            (Opencode, json!({"type":"tool_use","part":{"text":"private"}})),
            (Cursor, json!({"type":"result","is_error":false,"model":"different","result":"private"})),
            (Antigravity, json!({"event":"result","result":{"status":"ERROR","response":"private"}})),
            (Openclaw, json!({"ok":true,"status":"ok","toolSummary":{"calls":1},"final":"private"})),
            (Openclaw, json!({"ok":true,"status":"ok","bridgeCalls":{"search":1},"final":"private"})),
            (Openclaw, json!({"ok":true,"status":"ok","assistantTurns":2,"final":"private"})),
        ] {
            let error = response(kind, MODEL, &event.to_string()).unwrap_err();
            assert!(!error.to_string().contains("private"));
        }
        let agy = format!(
            "{}\n{}",
            json!({"event":"step_update","step_update":{"step_type":"tool"}}),
            json!({"event":"result","result":{"status":"SUCCESS","response":ACTION}})
        );
        assert!(response(Antigravity, MODEL, &agy).is_err());
    }
}
