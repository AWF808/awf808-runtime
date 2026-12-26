//! Provider answers that Core has not stored yet.
//!
//! An answer cannot be asked for twice, so it reaches the disk of the node
//! before it is sent to Core, and stays there until Core has it.

use crate::client::types;
use crate::{
    execution::link::{Failure, Link, Tries, check_address},
    node::config::write_private,
};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Serialize, Deserialize)]
struct Entry {
    core: String,
    /// Session credential. After the session ends it can only add evidence.
    credential: String,
    response: types::RecordResponse,
}

#[derive(Clone)]
pub struct Spool {
    folder: PathBuf,
    core: String,
    credential: String,
}

impl Spool {
    pub fn new(folder: PathBuf, core: &str, credential: &str) -> Spool {
        Spool { folder, core: core.into(), credential: credential.into() }
    }

    /// Stores the answer here first and then in Core.
    pub async fn record(&self, link: &Link, response: types::RecordResponse) -> Result<types::ExternalAction, Failure> {
        let path = self.folder.join(format!("{}.json", response.call_id));
        let entry = Entry { core: self.core.clone(), credential: self.credential.clone(), response };
        let kept = serde_json::to_vec(&entry).map_err(anyhow::Error::from).and_then(|text| write_private(&path, &text));
        if let Err(e) = kept {
            tracing::error!(call_id = %entry.response.call_id, error = %format!("{e:#}"), "the provider answer is only in memory");
        }
        let sent = deliver(link, &entry.response).await;
        if sent.is_ok() {
            let _ = fs::remove_file(&path);
        }
        sent
    }
}

async fn deliver(link: &Link, response: &types::RecordResponse) -> Result<types::ExternalAction, Failure> {
    // An interrupted flush and the original delivery are the same write,
    // even when the process that chose the identity has disappeared.
    let request = format!("response-{}", response.call_id);
    let mut tries = Tries::new(link);
    loop {
        match link.client().record_response(&request, response).await {
            Ok(done) => return Ok(done.into_inner().data),
            Err(error) => tries.again(error.into()).await?,
        }
    }
}

/// Sends what earlier sessions could not. Returns how many answers remain.
pub async fn flush(folder: &Path, private_network: bool) -> usize {
    let mut left = 0;
    for file in fs::read_dir(folder).into_iter().flatten().flatten() {
        let path = file.path();
        if path.extension().is_none_or(|e| e != "json") {
            continue;
        }
        let entry: Entry = match fs::read(&path).map_err(anyhow::Error::from).and_then(|text| Ok(serde_json::from_slice(&text)?)) {
            Ok(entry) => entry,
            Err(e) => {
                tracing::error!(path = %path.display(), error = %e, "a stored provider answer cannot be read");
                left += 1;
                continue;
            }
        };
        let ready = check_address(&entry.core, private_network).and_then(|_| Link::new(&entry.core, Some(&entry.credential)));
        let Ok(link) = ready else {
            left += 1;
            continue;
        };
        match deliver(&link, &entry.response).await {
            Ok(_) => {
                let _ = fs::remove_file(&path);
            }
            Err(error) => {
                left += 1;
                tracing::warn!(call_id = %entry.response.call_id, %error, "a provider answer still awaits delivery");
            }
        }
    }
    left
}
