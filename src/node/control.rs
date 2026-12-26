//! Local capacity controls. A pause belongs to one registration and survives
//! a service restart. Only a workspace administrator can revoke access.
use super::{
    config::{Layout, write_private},
    identity::{Lock, Registration},
    service,
};
use crate::{
    client::types::{PollNode, Reason},
    execution::link::{Failure, Link, check_address},
};
use anyhow::{Context, Result, bail, ensure};
use std::{fs, io, path::Path, time::Duration};

fn remove_if_present(file: &Path) -> Result<()> {
    match fs::remove_file(file) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        other => Ok(other?),
    }
}

pub fn paused(layout: &Layout, node: &Registration) -> Result<bool> {
    layout.home.join(format!("paused-{}", node.node_id)).try_exists().map_err(Into::into)
}

pub fn resume(layout: &Layout, node: &Registration) -> Result<()> {
    remove_if_present(&layout.home.join(format!("paused-{}", node.node_id)))
}

/// A failed diagnostic write must not abort a task that already has a claim.
pub(super) fn record(layout: &Layout, active: usize) {
    if let Err(error) = write_private(&layout.home.join("active-sessions"), active.to_string().as_bytes()) {
        tracing::warn!(%error, "cannot update the local session count");
    }
}

pub(super) fn draining(layout: &Layout, node: &Registration) -> bool {
    paused(layout, node).unwrap_or_else(|error| {
        tracing::warn!(%error, "cannot read the pause setting, declining new work");
        true
    })
}

/// A crash can leave a count on disk. Without a live process it is stale.
pub fn activity(layout: &Layout) -> Result<(bool, usize)> {
    if Lock::try_acquire(&layout.lock())?.is_some() {
        return Ok((false, 0));
    }
    let count = match fs::read_to_string(layout.home.join("active-sessions")) {
        Ok(value) => value.parse()?,
        Err(e) if e.kind() == io::ErrorKind::NotFound => 0,
        Err(e) => return Err(e.into()),
    };
    Ok((true, count))
}

pub async fn down(layout: &Layout, wait: bool) -> Result<()> {
    let node = Registration::load(layout)?.context("No paired node in this folder")?;
    write_private(&layout.home.join(format!("paused-{}", node.node_id)), b"paused")?;
    let (_, count) = activity(layout)?;
    println!("Pausing {}. No new sessions will start. Existing sessions ({count}) can finish. Resume with awf-runtime up.", node.name);
    if wait {
        loop {
            if let Some(_lock) = Lock::try_acquire(&layout.lock())? {
                ensure!(
                    paused(layout, &node)? && Registration::load(layout)?.is_some_and(|n| n.node_id == node.node_id),
                    "The node was resumed or replaced while waiting"
                );
                println!("The Runtime has stopped.");
                break;
            }
            ensure!(paused(layout, &node)?, "The node was resumed while waiting");
            tokio::time::sleep(Duration::from_millis(250)).await;
        }
    }
    Ok(())
}

pub async fn remove(layout: &Layout, private: bool, confirm: Option<uuid::Uuid>) -> Result<()> {
    let _lock = Lock::acquire(&layout.lock()).context("Run awf-runtime down --wait before removing this node")?;
    let node = Registration::load(layout)?.context("No paired node in this folder")?;
    ensure!(
        confirm == Some(node.node_id),
        "Revoke {} in Execution Nodes for workspace {}. Then run awf-runtime remove --confirm {} to forget this registration. The Codex sign-in stays.",
        node.name,
        node.workspace_id,
        node.node_id
    );
    check_address(&node.core, private)?;
    let link = Link::new(&node.core, Some(&node.credential))?;
    // Only poll with an exclusive lock and zero capacity. A network error,
    // proxy failure or generic denial does not establish withdrawal.
    let check = PollNode { free: 0, running: vec![], declined: vec![], wait: Some(0) };
    match link.client().poll_node(&check).await.map_err(Failure::from) {
        Ok(_) => bail!("This registration is still valid. Revoke it in Execution Nodes before removing it here"),
        Err(why) if why.reason() == Some(Reason::Unauthenticated) => {}
        Err(why) => return Err(why.context("Could not verify withdrawal. Registration retained")),
    }
    if service::installed_for(layout)? {
        service::uninstall()?;
    }
    resume(layout, &node)?;
    remove_if_present(&layout.home.join("pairing.json"))?;
    fs::remove_file(layout.registration())?;
    println!("Removed {}. Run awf-runtime up for a fresh approval.", node.name);
    Ok(())
}

/// Small local snapshot for the desktop. No polling Cloud, reading task text
/// or opening a model connection to refresh a menu.
#[derive(serde::Serialize, serde::Deserialize)]
struct Snapshot {
    node_id: uuid::Uuid,
    last_contact: Option<chrono::DateTime<chrono::Utc>>,
    tasks: usize,
}

pub(crate) struct Activity {
    path: std::path::PathBuf,
    data: std::sync::Mutex<Snapshot>,
}

impl Activity {
    pub(crate) fn new(layout: &Layout, node_id: uuid::Uuid) -> Self {
        let activity =
            Self { path: layout.home.join("activity.json"), data: std::sync::Mutex::new(Snapshot { node_id, last_contact: None, tasks: 0 }) };
        activity.update(|_| true);
        activity
    }

    fn update(&self, change: impl FnOnce(&mut Snapshot) -> bool) {
        let mut state = self.data.lock().unwrap_or_else(|error| error.into_inner());
        if change(&mut state) {
            let result = serde_json::to_vec(&*state).map_err(anyhow::Error::from).and_then(|data| write_private(&self.path, &data));
            if let Err(error) = result {
                tracing::warn!(%error, "cannot update desktop activity");
            }
        }
    }

    pub(crate) fn contact(&self) {
        self.update(|state| {
            let now = chrono::Utc::now();
            if state.last_contact.is_some_and(|last| (now - last).num_seconds() < 10) {
                return false;
            }
            state.last_contact = Some(now);
            true
        });
    }

    pub(crate) fn claim(&self) -> ActiveTask<'_> {
        self.update(|state| {
            state.tasks += 1;
            true
        });
        ActiveTask(self)
    }
}

pub(crate) struct ActiveTask<'a>(&'a Activity);

impl Drop for ActiveTask<'_> {
    fn drop(&mut self) {
        self.0.update(|state| {
            state.tasks -= 1;
            true
        });
    }
}

pub fn desktop(layout: &Layout) -> Result<serde_json::Value> {
    let node = Registration::load(layout)?.context("Pair this computer with awf-runtime up before opening the menu")?;
    let (running, _) = activity(layout)?;
    let snapshot = fs::read(layout.home.join("activity.json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Snapshot>(&bytes).ok())
        .filter(|s| running && s.node_id == node.node_id);
    let last = snapshot.as_ref().and_then(|s| s.last_contact);
    let connected = last.is_some_and(|at| (0..45).contains(&(chrono::Utc::now() - at).num_seconds()));
    Ok(serde_json::json!({
        "name": node.name, "node": node.node_id, "workspace": node.workspace_id, "hosted": node.core.trim_end_matches('/') == "https://app.awf808.com/runtime",
        "running": running, "connected": connected, "paused": paused(layout, &node)?,
        "tasks": snapshot.map_or(0, |s| s.tasks), "installed": service::installed_for(layout).unwrap_or(false)
    }))
}
