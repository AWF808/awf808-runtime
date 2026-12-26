//! The registered node and what it stores.

pub mod config;
pub mod control;
pub mod identity;
#[cfg(not(windows))]
pub mod service;
#[cfg(windows)]
#[path = "windows.rs"]
pub mod service;

use crate::client::types::*;
use crate::{
    VERSION,
    execution::{
        self,
        link::{Failure, Link, ask, backoff},
    },
    harnesses::{codex, external},
    sandbox::Sandbox,
    telemetry,
    tools::{adapters::Adapters, spool},
};
use anyhow::{Context, Result, ensure};
use config::{Layout, Settings};
use identity::Registration;
use std::{collections::HashMap, sync::Arc, time::Duration};
use tokio::task::JoinSet;
use tokio_util::sync::CancellationToken;

/// The registration of this node was withdrawn. Trying again changes nothing.
#[derive(Debug, thiserror::Error)]
#[error("{0}. Pair this computer again to use it")]
pub struct Withdrawn(String);

fn refused(why: Failure, what: &str) -> anyhow::Error {
    if why.reason() == Some(Reason::Unauthenticated) { Withdrawn(format!("{what}. {why}")).into() } else { why.context(what) }
}

/// Shared installation settings. No session receives the node credential.
pub(crate) struct Host {
    pub activity: control::Activity,
    pub settings: Settings,
    pub layout: Layout,
    pub core: String,
    pub sandbox: Sandbox,
    pub adapters: Adapters,
    pub codex: HarnessCapability,
    pub workers: external::Workers,
}

pub async fn serve(
    settings: Settings,
    layout: Layout,
    registration: Registration,
    sandbox: Sandbox,
    isolation: IsolationReport,
    once: bool,
) -> Result<()> {
    #[cfg(windows)]
    crate::sandbox::require_native_worker()?;
    ensure!(isolation.enforced, "This node did not pass its isolation checks");
    ensure!((1..=256).contains(&settings.capacity), "Choose a capacity between 1 and 256");
    execution::link::check_address(&registration.core, settings.private_network)?;
    if control::paused(&layout, &registration)? {
        tracing::info!("this node stays paused until awf-runtime up");
        return Ok(());
    }
    control::record(&layout, 0);
    execution::workspace::sweep(&layout.attempts());
    telemetry::expire(&layout.diagnostics());
    #[allow(unused_mut, reason = "a distribution without adapters adds nothing")]
    let mut adapters = Adapters::default();
    let codex = codex::capability(&settings, &layout, Some(&registration)).await;
    #[cfg(windows)]
    ensure!(codex.ready, "{}", codex.detail.as_deref().unwrap_or("Check the Codex sign-in"));
    let workers = external::Workers::load(&settings, &layout).await?;
    let mut harnesses = vec![codex.clone()];
    harnesses.extend(workers.capabilities().cloned());
    let capabilities = NodeCapabilities {
        interface_version: crate::client::INTERFACE_VERSION.into(),
        runtime_version: VERSION.into(),
        os: std::env::consts::OS.into(),
        arch: std::env::consts::ARCH.into(),
        isolation,
        harnesses,
        adapters: adapters.names(),
        capacity: settings.capacity,
    };
    let link = Link::new(&registration.core, Some(&registration.credential))?;
    let host = Arc::new(Host {
        activity: control::Activity::new(&layout, registration.node_id),
        settings,
        layout,
        core: registration.core.clone(),
        sandbox,
        adapters,
        codex,
        workers,
    });
    let body = ConnectNode { capabilities };
    let mut running = HashMap::<uuid::Uuid, CancellationToken>::new();
    let mut sessions = JoinSet::<(uuid::Uuid, bool)>::new();
    let mut connect = true;
    let mut reconcile = false;
    let mut failures = 0;
    let mut failed = false;
    let stop = shutdown();
    tokio::pin!(stop);
    let mut flush = None;
    let mut next_flush = tokio::time::Instant::now();
    let result = 'worker: loop {
        while let Some(done) = sessions.try_join_next() {
            match done {
                Ok((id, ok)) => {
                    running.remove(&id);
                    control::record(&host.layout, running.len());
                    failed |= !ok;
                }
                Err(error) => break 'worker Err(anyhow::anyhow!("Worker stopped unexpectedly: {error}")),
            }
        }
        let paused = control::draining(&host.layout, &registration);
        if paused && running.is_empty() {
            tracing::info!("this node has finished its sessions and is paused");
            break Ok(());
        }
        if connect {
            let reply = tokio::select! {
                () = &mut stop => break Ok(()),
                reply = async { ask!(&link, |client, _| client.connect_node(&body)) } => reply,
            };
            match reply {
                Ok(node) => {
                    ensure!(
                        node.id == registration.node_id && node.workspace_id == registration.workspace_id,
                        "This registration belongs to another node or workspace"
                    );
                    // On restart, the server may still know sessions this process
                    // cannot resume. First settle exactly those missing sessions
                    // with zero capacity. A reconnect retains live local IDs.
                    reconcile = node.active_sessions > 0;
                    tracing::info!(node = %node.id, reconcile, "connected");
                    connect = false;
                    host.activity.contact();
                }
                Err(why) if !once && why.passes() => {
                    tracing::warn!(%why, "waiting for AWF808");
                    tokio::select! { () = &mut stop => break Ok(()), () = retry(&mut failures) => continue }
                }
                Err(error) => break Err(refused(error, "This node could not connect")),
            }
        }
        if tokio::time::Instant::now() >= next_flush && flush.as_ref().is_none_or(tokio::task::JoinHandle::is_finished) {
            let folder = host.layout.spool();
            let private = host.settings.private_network;
            flush = Some(tokio::spawn(async move { spool::flush(&folder, private).await }));
            next_flush = tokio::time::Instant::now() + Duration::from_secs(30);
        }
        let poll = PollNode {
            free: if paused || reconcile { 0 } else { host.settings.capacity - running.len() as i64 },
            running: running.keys().copied().collect(),
            declined: Vec::new(),
            wait: Some(if once || reconcile {
                0
            } else if running.is_empty() {
                20
            } else {
                1
            }),
        };
        // A poll may already have opened a session. The next poll names only
        // sessions that actually reached us, so Core can recover missing ones.
        let reply = tokio::select! {
            () = &mut stop => break Ok(()),
            reply = link.client().poll_node(&poll) => reply.map_err(Failure::from),
        };
        let offers = match reply {
            Ok(reply) => reply.into_inner(),
            Err(why) if !once && why.passes() => {
                tracing::warn!(%why, "lost contact with AWF808");
                connect = true;
                tokio::select! { () = &mut stop => break Ok(()), () = retry(&mut failures) => continue }
            }
            Err(error) => break Err(refused(error, "AWF808 refused this node")),
        };
        host.activity.contact();
        failures = 0;
        for id in offers.stop {
            if let Some(token) = running.get(&id) {
                token.cancel();
            }
        }
        if reconcile {
            if !offers.launches.is_empty() {
                break Err(anyhow::anyhow!("Received work during zero-capacity recovery"));
            }
            tracing::info!(live = running.len(), "reconciled sessions before accepting new work");
            reconcile = false;
            continue;
        }
        for launch in offers.launches {
            // Down can arrive during a long poll. Do not begin those sessions.
            // A zero-capacity exchange reconciles the unaccepted offers.
            if control::draining(&host.layout, &registration) {
                // The declined field takes occurrence IDs. Unstarted sessions
                // are instead omitted from running so the server closes them.
                let drain = PollNode { free: 0, running: running.keys().copied().collect(), declined: vec![], wait: Some(0) };
                if link.client().poll_node(&drain).await.is_err() {
                    tracing::warn!("missed the final heartbeat, AWF808 will reconcile the session on expiry or reconnect");
                }
                break;
            }
            let id = launch.session_id;
            let stop = CancellationToken::new();
            running.insert(id, stop.clone());
            control::record(&host.layout, running.len());
            let host = host.clone();
            sessions.spawn(async move {
                let result = execution::session(host, launch, stop).await;
                if let Err(error) = &result {
                    tracing::error!(session = %id, error = %error, "the session stopped");
                }
                (id, result.is_ok())
            });
        }
        if once {
            break Ok(());
        }
    };
    if !once || result.is_err() {
        for token in running.values() {
            token.cancel();
        }
    }
    while let Some(done) = sessions.join_next().await {
        failed |= !done.context("wait for a worker")?.1;
    }
    if let Some(flush) = flush {
        let _ = flush.await;
    }
    result?;
    ensure!(!once || !failed, "A session stopped before it submitted a result. See the node's private diagnostics");
    Ok(())
}

async fn retry(failures: &mut u32) {
    let delay = backoff(*failures, Duration::from_millis(250), Duration::from_secs(15));
    *failures = failures.saturating_add(1);
    tokio::time::sleep(delay).await;
}

#[cfg(windows)]
async fn shutdown() {
    let _ = tokio::signal::ctrl_c().await;
}

#[cfg(unix)]
async fn shutdown() {
    use tokio::signal::unix::{SignalKind, signal};
    if let Ok(mut terminate) = signal(SignalKind::terminate()) {
        tokio::select! {
            _ = terminate.recv() => {}
            _ = tokio::signal::ctrl_c() => {}
        }
    } else {
        let _ = tokio::signal::ctrl_c().await;
    }
}
