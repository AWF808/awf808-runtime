//! Windows preview for artifact tasks. There is no command implementation
//! or host path mapping in this build. Codex must also confirm isolated tools
//! and disabled network access before it can receive task context.
use std::path::PathBuf;

/// The API currently exposes one isolation bit. A file-only worker must
/// not advertise compatibility with tasks that require a shell.
pub const BLOCKER: &str =
    "This Windows preview cannot yet prove native process isolation or request artifact-only tasks. Use the Linux Runtime in WSL 2 for work.";

pub fn require_native_worker() -> anyhow::Result<()> {
    anyhow::bail!(BLOCKER)
}

pub struct Sandbox;

impl Sandbox {
    pub fn detect(reads: Vec<PathBuf>) -> Result<Self, String> {
        if !reads.is_empty() {
            return Err("Windows artifact tasks cannot mount folders".into());
        }
        Ok(Self)
    }

    pub fn name(&self) -> &'static str {
        "windows-artifacts-only"
    }
}

pub fn tool_folders() -> Vec<PathBuf> {
    Vec::new()
}

pub mod probe {
    use super::Sandbox;
    use crate::{
        client::types::{IsolationCheck, IsolationReport},
        execution::memory::Folder,
        node::config::Layout,
    };

    pub async fn test(_: &Layout, boundary: &Sandbox) -> anyhow::Result<IsolationReport> {
        let one = Folder::default();
        let two = Folder::default();
        let writes = one.write("sample.txt", b"ok").is_ok() && one.read("sample.txt").is_ok_and(|b| b == b"ok");
        let separated = two.read("sample.txt").is_err();
        let restricted = one.write("C:/sample.txt", b"denied").is_err() && Sandbox::detect(vec!["C:/".into()]).is_err();
        let checks = [
            ("artifact", writes, "An attempt can store and read an artifact"),
            ("separation", separated, "A second attempt has a separate workspace"),
            ("host_paths", restricted, "Host paths and mounts are unavailable"),
            ("native_worker", super::require_native_worker().is_ok(), super::BLOCKER),
        ]
        .into_iter()
        .map(|(name, passed, detail)| IsolationCheck { name: name.into(), passed, detail: Some(detail.into()) })
        .collect::<Vec<_>>();
        Ok(IsolationReport { mechanism: boundary.name().into(), enforced: checks.iter().all(|c| c.passed), checks })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::node::config::Layout;

    #[tokio::test]
    async fn in_memory_checks_cannot_enable_native_work() {
        let layout = Layout { home: PathBuf::new(), codex: PathBuf::new() };
        let sandbox = Sandbox::detect(vec![]).unwrap();
        let report = probe::test(&layout, &sandbox).await.unwrap();
        assert!(!report.enforced);
        assert!(report.checks.iter().any(|check| check.name == "separation" && check.passed));
        assert!(report.checks.iter().any(|check| check.name == "native_worker" && !check.passed));
        assert!(require_native_worker().is_err());
    }
}
