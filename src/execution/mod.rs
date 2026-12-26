//! One session, from its claim to its end.

pub mod hold;
pub mod link;
#[cfg(any(windows, test))]
pub mod memory;
#[cfg(windows)]
pub use memory as workspace;
#[cfg(not(windows))]
pub mod workspace;

use crate::client::types::*;
use crate::{
    checkpoints, harnesses,
    node::Host,
    telemetry::Trace,
    tools::{Tools, spool::Spool},
};
use anyhow::{Context, Result, bail, ensure};
use hold::Ending;
use link::{Failure, Link, ask};
use serde_json::{Value, json};
use std::sync::{Arc, OnceLock};
use tokio_util::sync::CancellationToken;

/// Only an accepted transition in Core ends an attempt with a result. Even a
/// clean harness exit leaves Core to recover the claim if it made no such write.
pub(crate) async fn session(host: Arc<Host>, launch: Launch, stop: CancellationToken) -> Result<()> {
    let id = launch.session_id;
    let link = Link::new(&host.core, Some(&launch.credential))?;
    let mut end = EndSession { reason: "The session stopped before it could report a result".into(), model: None, usage: None };
    let trace = Trace::open(&host.layout, id);
    trace.note("launched", json!({"agent":launch.agent_id, "team":launch.team_id, "seat":launch.seat_id, "harness":launch.harness}));
    let work = async {
        let tools = Tools {
            host: &host,
            launch: &launch,
            link: &link,
            hold: OnceLock::new(),
            folder: workspace::Folder::create(&host.layout, id)?,
            trace: &trace,
            stop: stop.clone(),
            spool: Spool::new(host.layout.spool(), &host.core, &launch.credential),
        };
        check(&tools, &mut end).await
    };
    let result = tokio::select! {
        result = work => result,
        () = stop.cancelled() => Err(anyhow::anyhow!("Core or the node stopped this session")),
        () = tokio::time::sleep(host.settings.attempt_limit()) => Err(anyhow::anyhow!("The session reached the node's time limit")),
    };
    stop.cancel();
    if let Err(error) = &result {
        trace.note("interrupted", json!({"error":format!("{error:#}")}));
    }
    trace.note("ending", json!({"reason":end.reason, "usage":end.usage, "model":end.model}));
    ask!(&link, |client, _| client.end_session(&end))?;
    result
}

/// A failed read never becomes an idle board check. Losing one race leaves
/// this session free to choose another item on the same seat.
async fn check(tools: &Tools<'_>, end: &mut EndSession) -> Result<()> {
    let mut cursor = None::<String>;
    let mut _active = None;
    let mut outcome = CheckOutcome::Idle;
    let mut eligible = 0;
    'pages: loop {
        let page = tools.board(cursor.as_deref(), None, Some(&tools.launch.seat_id), Some(OccurrenceState::Ready)).await?;
        if !page.items.is_empty() && outcome == CheckOutcome::Idle {
            outcome = CheckOutcome::NotEligible;
        }
        let ready = page.items.iter().filter(|item| item.prerequisites.is_empty());
        eligible += ready.clone().count() as i64;
        for item in ready {
            let read = tools.get(item.id).await?;
            if read.summary.state != OccurrenceState::Ready || read.summary.seat_id != Some(tools.launch.seat_id) {
                outcome = CheckOutcome::LostRace;
                continue;
            }
            match tools.claim(item.id, read.summary.revision).await {
                Ok(_) => {
                    _active = Some(tools.host.activity.claim());
                    outcome = CheckOutcome::Claimed;
                    break 'pages;
                }
                Err(e) => match e.downcast_ref::<Failure>().and_then(Failure::reason) {
                    Some(Reason::ClaimRaceLost | Reason::RevisionConflict) => outcome = CheckOutcome::LostRace,
                    Some(Reason::NotEligible) => {}
                    _ => return Err(e),
                },
            }
        }
        cursor = page.next_cursor;
        if cursor.is_none() {
            break;
        }
    }
    tools.trace.note("board", json!({"outcome":outcome, "eligible":eligible}));
    let check = BoardCheck { outcome, eligible };
    let recorded = tools.link.client().record_board_check(&check).await.map_err(Failure::from);
    let Some(hold) = tools.hold.get() else {
        recorded?;
        end.reason = format!("Board check ended with {outcome}");
        return Ok(());
    };
    if let Err(why) = recorded {
        // A missing count is no reason to give up claimed work.
        tools.trace.note("board_unrecorded", json!(why.to_string()));
    }
    let result = tokio::select! {
        result = attempt(tools, end) => result,
        () = hold.keep(tools.link) => Ok(()),
    };
    match hold.ending() {
        Some(Ending::Settled(reason)) => {
            end.reason.clone_from(reason);
            Ok(())
        }
        Some(Ending::Lost(why)) => bail!("The claim ended: {why}"),
        None => {
            result?;
            bail!("The harness finished without updating its task")
        }
    }
}

async fn attempt(tools: &Tools<'_>, end: &mut EndSession) -> Result<()> {
    let hold = tools.current()?;
    let context = ask!(tools.link, |core, _| core.get_session_context())?;
    let launch = tools.launch;
    ensure!(
        context.session_id == launch.session_id
            && context.team.id == launch.team_id
            && context.agent.id == launch.agent_id
            && context.seat.id == launch.seat_id,
        "Core returned context for another assignment"
    );
    let task = tools.get(hold.claim.occurrence_id).await?;
    let step = checkpoints::restore(tools, &task).await;
    let restored = match step {
        Ok(restored) => restored,
        Err(error) if error.downcast_ref::<Failure>().is_some_and(|f| matches!(f, Failure::Unreachable(_)) || f.ends_attempt()) => return Err(error),
        Err(error) => {
            tools.trace.note("restore_failed", json!(format!("{error:#}")));
            return tools
                .block(
                    "This attempt could not verify its inputs or saved progress",
                    "Check the pinned files, source access and the previous attempt before continuing",
                )
                .await;
        }
    };
    let mut inputs = serde_json::to_value(&context)?;
    inputs["restore"] = serde_json::to_value(restored)?;
    let decisions: Vec<_> = task.decisions.iter().filter_map(|request| request.answer.as_ref().map(|answer| answer.id)).collect();
    if !decisions.is_empty() {
        let body = Acknowledge { decision_ids: decisions };
        ask!(tools.link, |core, _| core.acknowledge_delivery(&body))?;
    }
    let task: Value = serde_json::to_value(task).context("prepare the claimed task")?;
    match launch.harness {
        HarnessKind::Codex => harnesses::codex::run(tools, &inputs, &task, end).await,
        _ => tools.host.workers.run(tools, &inputs, &task, end).await,
    }
}
