//! Pairing, the stored registration and the lock that keeps it single.

use super::config::{Layout, write_private};
use crate::client::types;
use crate::execution::link::{Link, ask};
use anyhow::{Context, Result, bail, ensure};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::{fs, path::Path, time::Duration};

/// What this node keeps after pairing. The credential identifies the node and
/// grants no task or tool.
#[derive(Clone, Serialize, Deserialize)]
pub struct Registration {
    pub core: String,
    pub workspace_id: uuid::Uuid,
    pub node_id: uuid::Uuid,
    pub name: String,
    pub credential: String,
}

impl Registration {
    pub fn load(layout: &Layout) -> Result<Option<Registration>> {
        let path = layout.registration();
        match fs::read(&path) {
            Ok(text) => Ok(Some(serde_json::from_slice(&text).with_context(|| format!("read {}", path.display()))?)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e).with_context(|| format!("read {}", path.display())),
        }
    }
}

/// A stable identity of this installation that an operator can compare.
pub fn machine(layout: &Layout) -> Result<String> {
    let path = layout.machine();
    if let Ok(known) = fs::read_to_string(&path) {
        return Ok(known.trim().to_owned());
    }
    #[cfg(windows)]
    let host = std::env::var("COMPUTERNAME").unwrap_or_else(|_| "node".to_owned());
    #[cfg(unix)]
    let host = rustix::system::uname().nodename().to_string_lossy().split('.').next().unwrap_or("node").to_owned();
    let id = uuid::Uuid::new_v4().simple().to_string();
    let machine = format!("{host}-{}", &id[..8]);
    write_private(&path, machine.as_bytes())?;
    Ok(machine)
}

pub struct Pairing<'a> {
    pub core: &'a str,
    pub workspace_id: uuid::Uuid,
    pub name: &'a str,
    /// Discard an earlier registration of this folder.
    pub replace: bool,
}

/// Asks to join a workspace and waits until an admin confirms the shown code.
/// `show` receives the code and machine identity before the wait begins.
pub async fn pair(layout: &Layout, request: Pairing<'_>, show: impl FnOnce(&types::PairingRequested, &str)) -> Result<Registration> {
    #[cfg(windows)]
    crate::sandbox::require_native_worker()?;
    if let Some(known) = Registration::load(layout)?
        && !request.replace
    {
        bail!("This folder already holds the registration of node `{}`. Use `--replace` to pair it again", known.name);
    }
    let machine = machine(layout)?;
    let asked = begin(&request, &machine).await?;
    show(&asked, &machine);
    complete(layout, request, asked).await
}

/// Start the ten-minute window. Only display a code that can still be used.
pub async fn begin(request: &Pairing<'_>, machine: &str) -> Result<types::PairingRequested> {
    let link = Link::new(request.core, None)?;
    let platform = format!("{} {}", std::env::consts::OS, std::env::consts::ARCH);
    let body = types::RequestPairing { workspace_id: request.workspace_id, node_name: request.name.into(), machine: machine.into(), platform };
    let asked = ask!(&link, |core, _| core.request_pairing(&body)).map_err(|e| e.context("AWF808 did not accept the pairing request"))?;
    pairing_window(asked.expires_at, Utc::now())?;
    Ok(asked)
}

/// Redeem a specific request, including one resumed after a terminal disconnect.
pub async fn complete(layout: &Layout, request: Pairing<'_>, asked: types::PairingRequested) -> Result<Registration> {
    let link = Link::new(request.core, None)?;
    let remaining = pairing_window(asked.expires_at, Utc::now())?;
    let (node_id, credential) = tokio::time::timeout(remaining, redeem(&link, asked)).await.context(EXPIRED)??;
    let registration = Registration { core: request.core.into(), workspace_id: request.workspace_id, node_id, name: request.name.into(), credential };
    write_private(&layout.registration(), &serde_json::to_vec_pretty(&registration)?)?;
    Ok(registration)
}

const EXPIRED: &str = "The pairing request is expired. Run `awf-runtime pair` again for a new ten-minute code";

/// Stop waiting even if the service goes offline or the local clock runs behind.
fn pairing_window(expires_at: DateTime<Utc>, now: DateTime<Utc>) -> Result<Duration> {
    ensure!(expires_at > now, EXPIRED);
    Ok((expires_at - now).to_std()?.min(Duration::from_secs(600)))
}

async fn redeem(link: &Link, asked: types::PairingRequested) -> Result<(uuid::Uuid, String)> {
    let redeem = types::RedeemPairing { poll_token: asked.poll_token };
    loop {
        let outcome = ask!(link, |core, _| core.redeem_pairing(&asked.id, &redeem));
        let outcome = match outcome {
            Ok(outcome) => outcome,
            // The service may restart while a person reads the code.
            Err(why) if why.passes() => {
                tokio::time::sleep(Duration::from_secs(2)).await;
                continue;
            }
            Err(e) => return Err(e.context("AWF808 did not complete the pairing")),
        };
        match outcome.status {
            types::PairingStatus::Redeemed => return outcome.node_id.zip(outcome.credential).context("Code already redeemed. Start pairing again"),
            types::PairingStatus::Expired => bail!(EXPIRED),
            types::PairingStatus::Pending => tokio::time::sleep(Duration::from_secs(1)).await,
            status => bail!("The pairing request is {status}. Ask again"),
        }
    }
}

/// Held while a node runs. Two processes with one registration would end each
/// other's sessions.
pub struct Lock(#[allow(dead_code, reason = "the open file is the lock")] fs::File);

impl Lock {
    pub fn acquire(path: &Path) -> Result<Lock> {
        Self::try_acquire(path)?.with_context(|| {
            format!("Another Runtime already uses {}. Stop it, or give this one its own AWF_RUNTIME_HOME", path.parent().unwrap_or(path).display())
        })
    }

    pub fn try_acquire(path: &Path) -> Result<Option<Lock>> {
        let file = fs::OpenOptions::new().create(true).truncate(false).write(true).open(path).with_context(|| format!("open {}", path.display()))?;
        match file.try_lock() {
            Ok(()) => Ok(Some(Lock(file))),
            Err(fs::TryLockError::WouldBlock) => Ok(None),
            Err(fs::TryLockError::Error(error)) => Err(error).context("lock the Runtime folder"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pairing_wait_ends_at_expiry_and_never_exceeds_ten_minutes() {
        let now = Utc::now();
        assert!(pairing_window(now, now).is_err());
        assert!(pairing_window(now - chrono::Duration::seconds(1), now).is_err());
        assert_eq!(pairing_window(now + chrono::Duration::seconds(12), now).unwrap(), Duration::from_secs(12));
        assert_eq!(pairing_window(now + chrono::Duration::hours(1), now).unwrap(), Duration::from_secs(600));
    }
}
