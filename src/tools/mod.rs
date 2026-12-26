//! What stands between a harness and a provider.

pub mod adapters;
pub mod spool;

mod effects;

use crate::client::types::*;
use crate::{
    VERSION, checkpoints,
    execution::{
        hold::{Ending, Hold},
        link::{Failure, Link, ask},
        workspace::Folder,
    },
    node::Host,
    sandbox::Output,
    telemetry::Trace,
};
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::{sync::OnceLock, time::Duration};
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

/// Everything a harness may ask of one session. Credentials, generations,
/// revision tracking and provider permits stay on this side of the interface.
pub(crate) struct Tools<'a> {
    pub host: &'a Host,
    pub launch: &'a Launch,
    pub link: &'a Link,
    pub hold: OnceLock<Hold>,
    pub folder: Folder,
    pub trace: &'a Trace,
    pub stop: CancellationToken,
    pub spool: spool::Spool,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Board {
    seat_id: Option<Uuid>,
    state: Option<OccurrenceState>,
    cursor: Option<String>,
    limit: Option<i64>,
}

impl Tools<'_> {
    pub fn current(&self) -> Result<&Hold> {
        let hold = self.hold.get().context("Claim a task first")?;
        ensure!(hold.live() && !self.stop.is_cancelled(), "This attempt has ended");
        Ok(hold)
    }

    pub async fn board(
        &self,
        cursor: Option<&str>,
        limit: Option<i64>,
        seat: Option<&Uuid>,
        state: Option<OccurrenceState>,
    ) -> Result<OccurrenceSummaryPage> {
        Ok(ask!(self.link, |core, _| core.agent_get_tasks(cursor, limit, seat, state))?)
    }

    pub async fn get(&self, occurrence: Uuid) -> Result<Occurrence> {
        Ok(ask!(self.link, |core, _| core.agent_get_task(&occurrence))?)
    }

    pub async fn claim(&self, occurrence_id: Uuid, expected_revision: i64) -> Result<ClaimGranted> {
        ensure!(self.hold.get().is_none(), "This session has already made its one claim");
        let (version, provider, model) = match self.launch.harness {
            HarnessKind::Codex => {
                ensure!(self.host.codex.ready, "Codex is unavailable");
                (self.host.codex.version.as_str(), "openai", self.launch.model.clone())
            }
            #[allow(unreachable_patterns)]
            other => bail!("This Runtime cannot run {other} agents"),
        };
        let configuration =
            serde_json::Map::from_iter([("isolation".to_owned(), json!(self.host.sandbox.name())), ("runtime".to_owned(), json!(VERSION))]);
        let execution = Execution { harness_version: Some(version.into()), provider: Some(provider.into()), model, configuration };
        let body = ClaimTask { occurrence_id, expected_revision, execution };
        let asked = Instant::now();
        let grant = ask!(self.link, |core, request| core.agent_claim_task(request, &body))?.data;
        ensure!(grant.live && asked.elapsed().as_secs() < crate::client::LEASE_SECONDS, "The claim reply was late or replayed");
        self.trace.note("claimed", json!(grant.claim));
        self.hold.set(Hold::new(&grant, asked)).map_err(|_| anyhow::anyhow!("Another claim is already running"))?;
        Ok(grant)
    }

    pub async fn block(&self, description: &str, next_step: &str) -> Result<()> {
        let blocker = json!({"description":description,"resolver":"team_supervisor","next_step":next_step});
        self.call("update_task", json!({"change":"block","blocker":blocker})).await?;
        Ok(())
    }

    pub async fn command(&self, program: &str, args: &[&str]) -> Result<Output> {
        self.current()?;
        Ok(self.host.sandbox.run(self.folder.place(), program, args, Duration::from_secs(120), &self.stop).await?)
    }

    pub async fn call(&self, name: &str, mut args: Value) -> Result<Value> {
        ensure!(args.is_object(), "Tool arguments must be an object");
        self.trace.note("tool", json!({"name":name}));
        match name {
            "get_tasks" => {
                let query: Board = serde_json::from_value(args)?;
                return Ok(json!(self.board(query.cursor.as_deref(), query.limit, query.seat_id.as_ref(), query.state).await?));
            }
            "get_task" => return Ok(json!(self.get(serde_json::from_value(args["occurrence_id"].clone())?).await?)),
            "claim_task" => {
                let id = serde_json::from_value(args["occurrence_id"].clone())?;
                let revision = args["expected_revision"].as_i64().context("Give the observed revision")?;
                return Ok(json!(self.claim(id, revision).await?));
            }
            _ => {}
        }
        let hold = self.current()?;
        let _guard = hold.order.lock().await;
        self.current()?;
        ensure!(args.get("claim").is_none(), "The Runtime supplies the current claim");
        args["claim"] = json!(hold.claim);
        let result = self.write(hold, name, args).await;
        if let Err(error) = &result {
            self.trace.note("tool_refused", json!({"name":name, "reason":format!("{error:#}")}));
            if error.downcast_ref::<Failure>().is_some_and(Failure::ends_attempt) {
                hold.end(Ending::Lost(error.to_string()));
            }
        }
        result
    }

    async fn write(&self, hold: &Hold, name: &str, mut args: Value) -> Result<Value> {
        macro_rules! submit {
            ($operation:ident) => {{
                let body = serde_json::from_value(args)?;
                let reply = ask!(self.link, |core, request| core.$operation(request, &body))?;
                Ok(json!(reply.data))
            }};
        }
        match name {
            "create_task" => submit!(agent_create_task),
            "file_tool_request" => submit!(agent_file_tool_request),
            "file_skill_publish_request" => submit!(agent_file_skill_publish_request),
            "record_choice" => submit!(record_choice),
            "save_memory" => submit!(save_memory),
            "save_private_skill" => submit!(save_private_skill),
            "save_coach_report" => submit!(save_coach_report),
            "update_task" => {
                for field in ["failure", "usage", "model"] {
                    ensure!(args.get(field).is_none(), "Only the Runtime may set `{field}`");
                }
                if let Some(seen) = args.get("expected_revision") {
                    ensure!(seen.as_i64() == Some(hold.revision()), "Read the latest revision before making this change");
                }
                args["expected_revision"] = json!(hold.revision());
                let body: UpdateTask = serde_json::from_value(args)?;
                let updated = ask!(self.link, |core, request| core.agent_update_task(request, &body))?.data;
                hold.saw(updated.revision);
                if updated.state != OccurrenceState::InProgress {
                    hold.end(Ending::Settled(format!("Core accepted {}", body.change)));
                }
                Ok(json!(updated))
            }
            "request_decision" => {
                let body: RequestDecision = serde_json::from_value(args)?;
                let asked = ask!(self.link, |core, request| core.agent_request_decision(request, &body))?.data;
                if body.blocks.unwrap_or(true) {
                    hold.end(Ending::Settled("Waiting for a decision".into()));
                }
                Ok(json!(asked))
            }
            "save_checkpoint" => checkpoints::save(self, args).await,
            "read_artifact" => {
                let id = serde_json::from_value(args["version_id"].clone())?;
                let (version, bytes) = checkpoints::artifact(self, id).await?;
                if let Some(path) = args["path"].as_str() {
                    self.folder.write(path, &bytes).map_err(anyhow::Error::msg)?;
                    Ok(json!({"version":version, "path":path}))
                } else {
                    Ok(json!({"version":version, "content":std::str::from_utf8(&bytes).context("Give a path for binary content")?}))
                }
            }
            "publish_artifact" => self.publish(args).await,
            "use_tool" => self.read(args).await,
            "dispatch_action" => self.dispatch(hold, args).await,
            "observe_action" => self.observe(hold, serde_json::from_value(args["action_id"].clone())?).await,
            "list_unresolved_actions" => Ok(json!(ask!(self.link, |core, _| core.list_unresolved_actions())?)),
            "run_command" => {
                let script = args["script"].as_str().context("Give a shell script")?;
                let result = self.command("/bin/sh", &["-c", script]).await?;
                Ok(json!({"code":result.code, "stdout":result.stdout, "stderr":result.stderr, "timed_out":result.timed_out}))
            }
            _ => bail!("Unknown tool `{name}`"),
        }
    }

    async fn publish(&self, mut args: Value) -> Result<Value> {
        let fields = args.as_object_mut().context("Missing file details")?;
        let bytes = match (fields.remove("content"), fields.remove("path")) {
            (Some(Value::String(text)), None) => text.into_bytes(),
            (None, Some(Value::String(path))) => self.folder.read(&path).map_err(anyhow::Error::msg)?,
            _ => bail!("Give either content or the path of a workspace file"),
        };
        args["digest"] = json!(checkpoints::upload(self, bytes.into()).await?.digest);
        let body: PublishArtifact = serde_json::from_value(args)?;
        Ok(json!(ask!(self.link, |core, request| core.publish_artifact(request, &body))?.data))
    }
}
