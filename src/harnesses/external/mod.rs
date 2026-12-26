//! Optional, node-local model drivers. Only Runtime holds a claim or calls a tool.
//! Each request carries the authorized context and prior observations explicitly.
//! No model process receives an attempt directory or a Core client.

mod cli;
mod container;
mod native;

use super::schema::DEFINITIONS;
use crate::{
    VERSION,
    client::types::{EndSession, HarnessCapability, HarnessKind, Launch, ModelCapability},
    node::config::{Layout, Settings},
    tools::Tools,
};
use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{collections::HashSet, fs, path::Path, time::Duration};
use tokio::time::timeout;

const INSTRUCTIONS: &str = include_str!("../instructions.md");
const MAX_INPUT: usize = 2 << 20;
const MAX_OUTPUT: usize = 512 << 10;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Profile {
    harness: HarnessKind,
    model: String,
    endpoint: Option<String>,
    image: Option<String>,
    network: Option<String>,
    key_env: Option<String>,
}

enum Driver {
    Native(native::Native),
    Container(container::Container),
}

struct Worker {
    report: HarnessCapability,
    provider: String,
    driver: Option<Driver>,
}

#[derive(Default)]
pub struct Workers(Vec<Worker>);

/// Never include a key, profile contents or provider stderr in a diagnostic.
fn private_file(path: &Path) -> Result<Option<String>> {
    let metadata = match fs::symlink_metadata(path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        other => other.context("Check access to the harness configuration")?,
    };
    ensure!(metadata.is_file() && metadata.len() <= 65536, "Use a regular harness file no larger than 64 KiB");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        ensure!(metadata.permissions().mode() & 0o077 == 0, "Use mode 0600 for the harness configuration and keys");
    }
    Ok(Some(fs::read_to_string(path).context("Read the private harness file")?))
}

impl Profile {
    fn validate(&self) -> Result<()> {
        ensure!(
            matches!(
                self.harness,
                HarnessKind::ClaudeCode
                    | HarnessKind::Opencode
                    | HarnessKind::Awf808Native
                    | HarnessKind::Antigravity
                    | HarnessKind::GithubCopilot
                    | HarnessKind::Cursor
                    | HarnessKind::Pi
                    | HarnessKind::Hermes
                    | HarnessKind::Openclaw
            ),
            "This built-in harness cannot be reconfigured"
        );
        ensure!(
            !self.model.is_empty()
                && self.model.len() <= 100
                && !self.model.starts_with('-')
                && self.model.bytes().all(|b| b.is_ascii_alphanumeric() || b"._/:-".contains(&b)),
            "Set an explicit model identifier for {}",
            self.harness
        );
        if matches!(self.harness, HarnessKind::Hermes | HarnessKind::Opencode) {
            ensure!(
                self.model.split_once('/').is_some_and(|(provider, model)| !provider.is_empty() && !model.is_empty()),
                "{} requires provider/model",
                self.harness
            );
        }
        if self.harness == HarnessKind::Awf808Native {
            ensure!(
                self.endpoint.is_some() && self.image.is_none() && self.network.is_none() && self.key_env.is_none(),
                "AWF808 Native requires a local endpoint only"
            );
        } else {
            ensure!(
                self.endpoint.is_none() && self.image.is_some() && self.network.is_some() && self.key_env.is_some(),
                "Set image, network and key_env for {}",
                self.harness
            );
        }
        Ok(())
    }

    async fn prepare(&self, home: &Path) -> Result<(Driver, String)> {
        let key = private_file(&home.join(format!("{}.key", self.harness)))?;
        let key = key.as_deref().map(str::trim);
        if let Some(value) = key {
            ensure!(!value.is_empty() && value.bytes().all(|b| b.is_ascii_graphic()), "Provide one nonempty credential line");
        }
        if let Some(endpoint) = &self.endpoint {
            let client = native::Native::connect(endpoint, &self.model, key).await?;
            Ok((Driver::Native(client), VERSION.into()))
        } else {
            let (driver, version) = container::Container::prepare(self, key.context("Add the dedicated provider key to the Runtime home")?).await?;
            Ok((Driver::Container(driver), version))
        }
    }

    async fn worker(self, home: &Path) -> Worker {
        let mut report = HarnessCapability { harness: self.harness, ready: false, version: "unavailable".into(), models: Vec::new(), detail: None };
        let driver = match timeout(Duration::from_secs(60), self.prepare(home)).await {
            Ok(Ok((driver, version))) => {
                report.ready = true;
                report.version = version;
                report.models.push(ModelCapability { model: self.model, is_default: true, efforts: Vec::new() });
                Some(driver)
            }
            unavailable => {
                report.detail = Some(match unavailable {
                    Ok(Err(e)) => e.to_string(),
                    _ => "The harness did not respond within 60 seconds".into(),
                });
                None
            }
        };
        Worker { report, provider: self.harness.to_string(), driver }
    }
}

impl Workers {
    /// Missing file means no additional harnesses. Reject ambiguous configuration
    /// before running a client. A missing dependency only disables its own worker.
    pub async fn load(_settings: &Settings, layout: &Layout) -> Result<Self> {
        let Some(text) = private_file(&layout.home.join("harnesses.json"))? else {
            return Ok(Self::default());
        };
        // Do not start a model client on a host that cannot take work.
        #[cfg(windows)]
        crate::sandbox::require_native_worker()?;
        let profiles: Vec<Profile> = serde_json::from_str(&text).map_err(|_| anyhow::anyhow!("Check the profiles in harnesses.json"))?;
        let mut seen = HashSet::new();
        for p in &profiles {
            p.validate()?;
            ensure!(seen.insert(p.harness), "Configure {} only once per node", p.harness);
        }
        Ok(Self(futures::future::join_all(profiles.into_iter().map(|p| p.worker(&layout.home))).await))
    }

    pub fn capabilities(&self) -> impl Iterator<Item = &HarnessCapability> {
        self.0.iter().map(|worker| &worker.report)
    }

    fn selected(&self, launch: &Launch) -> Result<(&Worker, &str)> {
        let worker = self.0.iter().find(|w| w.report.harness == launch.harness && w.report.ready).context("The requested harness is unavailable")?;
        let model = &worker.report.models.first().context("The harness has no model")?.model;
        ensure!(launch.model.as_ref() == Some(model) && launch.reasoning_effort.is_none(), "Unsupported harness model or reasoning effort");
        Ok((worker, model))
    }

    pub(crate) fn execution(&self, launch: &Launch) -> Result<(&str, &str, Option<String>)> {
        let (worker, model) = self.selected(launch)?;
        Ok((&worker.report.version, &worker.provider, Some(model.into())))
    }

    pub(crate) async fn run(&self, tools: &Tools<'_>, context: &Value, task: &Value, end: &mut EndSession) -> Result<()> {
        let (worker, model) = self.selected(tools.launch)?;
        let driver = worker.driver.as_ref().context("Missing harness driver")?;
        let mut conversation = json!({"context":context,"occurrence":task,"history":[]});
        for _ in 0..64 {
            tools.current()?;
            ensure!(conversation.to_string().len() <= MAX_INPUT, "The harness context exceeded the request limit");
            let action = match driver {
                Driver::Native(client) => client.next(model, &conversation, end).await?,
                Driver::Container(container) => container.next(model, &conversation).await?,
            };
            tools.current()?;
            ensure!(DEFINITIONS.iter().any(|d| d["name"] == action.tool), "Unknown AWF tool");
            ensure!(action.arguments.is_object() && action.arguments.get("claim").is_none(), "Invalid tool arguments");
            end.model = Some(model.into());
            let result = tools.call(&action.tool, action.arguments.clone()).await;
            // Only an accepted transition can settle a claim. The outer session
            // distinguishes that outcome from a lost lease or cancellation.
            if tools.current().is_err() {
                return Ok(());
            }
            let reply = match result {
                Ok(value) if value.to_string().len() <= MAX_OUTPUT => json!({"result":value}),
                Ok(_) => json!({"error":"Result too large. Request a smaller page or use a file."}),
                Err(_) => json!({"error":"Runtime refused this operation. Check the schema and current task before continuing."}),
            };
            conversation["history"].as_array_mut().expect("history").push(json!({
                "tool":action.tool, "arguments":action.arguments, "observation":reply
            }));
        }
        bail!("The harness reached its step limit without settling the claim")
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Action {
    tool: String,
    arguments: Value,
}

impl Action {
    fn parse(text: &str) -> Result<Self> {
        serde_json::from_str(text).map_err(|_| anyhow::anyhow!("Expected one JSON AWF tool call"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_profiles_and_actions_fail_closed() {
        let mut profile: Profile =
            serde_json::from_value(json!({"harness":"pi","model":"provider/id","image":"pi:1","network":"none","key_env":"OPENAI_API_KEY"})).unwrap();
        assert!(profile.validate().is_ok());
        for invalid in ["", "-other", "in valid"] {
            profile.model = invalid.into();
            assert!(profile.validate().is_err());
        }
        profile.harness = HarnessKind::Antigravity;
        profile.model = "gemini-3.1-pro".into();
        assert!(profile.validate().is_ok());
        profile.model = "model".into();
        profile.harness = HarnessKind::Codex;
        assert!(profile.validate().is_err());
        profile.harness = HarnessKind::Awf808Native;
        assert!(profile.validate().is_err());
        for invalid in ["done", r#"{"tool":"update_task","arguments":{},"claim":"other"}"#, r#"{} {}"#] {
            assert!(Action::parse(invalid).is_err());
        }
    }

    #[tokio::test]
    async fn credentials_are_private_and_missing_dependencies_cannot_claim() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let home = tempfile::tempdir().unwrap();
        let file = home.path().join("pi.key");
        let profile: Profile =
            serde_json::from_value(json!({"harness":"pi","model":"provider/id","image":"pi:1","network":"none","key_env":"OPENAI_API_KEY"})).unwrap();
        let entry = profile.worker(home.path()).await;
        assert!(!entry.report.ready && entry.report.models.is_empty() && entry.driver.is_none());
        fs::write(&file, "fixture-only").unwrap();
        fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).unwrap();
        assert!(private_file(&file).is_err());
        let alias = home.path().join("other.key");
        symlink(&file, &alias).unwrap();
        assert!(private_file(&alias).is_err());
    }

    #[test]
    fn a_launch_must_match_one_ready_driver_and_model() {
        let worker = Worker {
            report: HarnessCapability {
                harness: HarnessKind::Pi,
                ready: true,
                version: "1.0".into(),
                detail: None,
                models: vec![ModelCapability { model: "provider/id".into(), efforts: vec![], is_default: true }],
            },
            provider: "pi".into(),
            driver: None,
        };
        let workers = Workers(vec![worker]);
        let id = uuid::Uuid::nil();
        let mut launch: Launch = serde_json::from_value(json!({"agent_id":id,"agent_name":"fixture","credential":"fixture",
            "expires_at":chrono::Utc::now(),"harness":"pi","model":"provider/id","seat_id":id,"seat_name":"fixture",
            "session_id":id,"team_id":id,"team_name":"fixture","trigger":"ready"}))
        .unwrap();
        assert_eq!(workers.execution(&launch).unwrap().1, "pi");
        launch.harness = HarnessKind::Hermes;
        assert!(workers.execution(&launch).is_err());
        launch.harness = HarnessKind::Pi;
        launch.reasoning_effort = Some("high".into());
        assert!(workers.execution(&launch).is_err());
        launch.reasoning_effort = None;
        launch.model = Some("other".into());
        assert!(workers.execution(&launch).is_err());
        launch.model = None;
        assert!(workers.execution(&launch).is_err());
    }
}
