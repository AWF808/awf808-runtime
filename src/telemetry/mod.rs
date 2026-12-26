//! Private diagnostics of a node.
//!
//! Each attempt writes one file that correlates tool calls, harness events and
//! failures. The files stay on the node. Board records never quote them.

use crate::node::config::Layout;
use serde_json::{Value, json};
use std::{
    fs,
    io::Write,
    path::Path,
    sync::Mutex,
    time::{Duration, SystemTime},
};
use tracing_subscriber::{EnvFilter, fmt};

const KEEP: Duration = Duration::from_secs(14 * 24 * 60 * 60);
/// One harness cannot fill the disk of the node.
const MOST: u64 = 16 << 20;

/// Sends the log of this process to standard error.
pub fn start(json: bool) {
    let filter = EnvFilter::try_from_env("AWF_LOG").unwrap_or_else(|_| "info".into());
    let log = fmt().with_env_filter(filter).with_writer(std::io::stderr);
    let _ = if json { log.json().try_init() } else { log.try_init() };
}

/// The private record of one session.
pub struct Trace {
    file: Mutex<Option<(fs::File, u64)>>,
}

impl Trace {
    pub fn open(layout: &Layout, session: uuid::Uuid) -> Trace {
        let path = layout.diagnostics().join(format!("{session}.jsonl"));
        let file = fs::OpenOptions::new().create(true).append(true).open(&path);
        if let Err(e) = &file {
            tracing::warn!(path = %path.display(), error = %e, "diagnostics are not recorded");
        }
        Trace { file: Mutex::new(file.ok().map(|f| (f, 0))) }
    }

    pub fn note(&self, event: &str, detail: Value) {
        let line = json!({"at": chrono::Utc::now(), "event": event, "detail": detail}).to_string() + "\n";
        let mut file = self.file.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((open, size)) = file.as_mut().filter(|(_, size)| *size < MOST) {
            *size += line.len() as u64;
            let _ = open.write_all(line.as_bytes());
        }
    }
}

/// Removes diagnostics that are older than two weeks.
pub fn expire(folder: &Path) {
    let Ok(entries) = fs::read_dir(folder) else { return };
    let now = SystemTime::now();
    for entry in entries.flatten() {
        let old = entry.metadata().and_then(|m| m.modified()).is_ok_and(|at| now.duration_since(at).is_ok_and(|age| age > KEEP));
        if old {
            let _ = fs::remove_file(entry.path());
        }
    }
}
