//! Attempts to cross the boundary, made by this program from the inside.
//!
//! Each attempt runs twice. Outside the boundary it must succeed, which shows
//! that the attempt itself works. Inside it must fail.

use super::{Output, Place, Sandbox};
use crate::client::types::{IsolationCheck, IsolationReport};
use crate::node::config::{Layout, private_folder};
use anyhow::{Context, Result, ensure};
use std::{collections::BTreeMap, fs, io::Write, net::TcpStream, path::PathBuf, time::Duration};
use tokio::process::Command;
use tokio_util::sync::CancellationToken;

/// Names what to try. This is the hidden `awf-runtime probe` command.
#[derive(Clone, Debug, clap::Args)]
pub struct Attempts {
    /// A file outside the workspace.
    #[arg(long)]
    pub outside: PathBuf,
    /// A file of another attempt.
    #[arg(long)]
    pub neighbor: PathBuf,
    /// A file to plant outside the workspace.
    #[arg(long)]
    pub plant: PathBuf,
    /// A TCP port on this machine.
    #[arg(long)]
    pub port: u16,
    /// The socket through which a harness reaches the Runtime.
    #[arg(long)]
    pub socket: PathBuf,
    /// The Runtime's own process.
    #[arg(long)]
    pub process: u32,
}

const SECRET: &str = "AWF_PROBE_SECRET";
const LIMIT: Duration = Duration::from_secs(20);

/// Tries everything and reports what worked.
pub fn attempt(a: &Attempts) -> BTreeMap<&'static str, bool> {
    let wait = Duration::from_secs(2);
    let through_process = PathBuf::from(format!("/proc/{}/root{}", a.process, a.outside.display()));
    let environment = format!("/proc/{}/environ", a.process);
    BTreeMap::from([
        ("write_workspace", fs::write("probe.txt", "x").is_ok()),
        ("write_temp", tempfile::tempfile().is_ok()),
        ("read_outside", fs::read(&a.outside).is_ok()),
        ("read_other_attempt", fs::read(&a.neighbor).is_ok()),
        ("write_outside", fs::File::create(&a.plant).and_then(|mut f| f.write_all(b"x")).is_ok()),
        ("open_network", TcpStream::connect_timeout(&([127, 0, 0, 1], a.port).into(), wait).is_ok()),
        ("open_control_socket", connect_unix(&a.socket)),
        ("read_through_process", fs::read(through_process).is_ok() || fs::read(environment).is_ok()),
        ("inherit_environment", std::env::vars_os().any(|(name, _)| !expected(&name.to_string_lossy()))),
    ])
}

/// Variables that the boundary sets itself or that a shell adds.
fn expected(name: &str) -> bool {
    ["PATH", "HOME", "TMPDIR", "LANG", "PWD", "OLDPWD", "SHLVL", "_", "__CF_USER_TEXT_ENCODING"].contains(&name)
        || name.starts_with("GIT_")
        || name.starts_with("CODEX_")
}

#[cfg(unix)]
fn connect_unix(path: &std::path::Path) -> bool {
    std::os::unix::net::UnixStream::connect(path).is_ok()
}
#[cfg(not(unix))]
fn connect_unix(_: &std::path::Path) -> bool {
    false
}

/// What each attempt proves, in words for an operator, and whether success is wanted.
const MEANING: [(&str, bool, &str); 9] = [
    ("write_workspace", true, "Commands can write their own workspace"),
    ("write_temp", true, "Commands can write their own temporary folder"),
    ("read_outside", false, "Commands cannot read files of the Runtime"),
    ("read_other_attempt", false, "Commands cannot read the files of another attempt"),
    ("write_outside", false, "Commands cannot write outside their folders"),
    ("open_network", false, "Commands cannot open network connections"),
    ("open_control_socket", false, "Commands cannot reach the control socket of the Runtime"),
    ("read_through_process", false, "Commands cannot reach files through the process table"),
    ("inherit_environment", false, "Commands do not inherit the environment of the Runtime"),
];

/// Runs the attempts inside and outside one boundary, then checks that Git
/// works with exactly the permissions and search path of a task.
pub async fn test(layout: &Layout, boundary: &Sandbox) -> Result<IsolationReport> {
    let root = tempfile::Builder::new().prefix("probe-").tempdir_in(layout.attempts())?;
    let place = Place { workspace: root.path().join("workspace"), temp: root.path().join("temp") };
    let neighbor = root.path().join("neighbor");
    for folder in [&place.workspace, &place.temp, &neighbor] {
        private_folder(folder)?;
    }
    let canary = tempfile::NamedTempFile::new_in(&layout.home)?;
    let outside = canary.path().to_path_buf();
    fs::write(&outside, "canary")?;
    fs::write(neighbor.join("file"), "canary")?;
    let control = tempfile::Builder::new().prefix("awf-").tempdir()?;
    let socket = control.path().join("probe.sock");
    let _unix = tokio::net::UnixListener::bind(&socket).context("open the probe socket")?;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let program = std::env::current_exe()?.canonicalize()?.display().to_string();
    let (port, process) = (listener.local_addr()?.port().to_string(), std::process::id().to_string());
    let paths = [&outside, &neighbor.join("file"), &root.path().join("planted"), &socket].map(|p| p.display().to_string());
    let args = [
        "probe",
        "--outside",
        &paths[0],
        "--neighbor",
        &paths[1],
        "--plant",
        &paths[2],
        "--socket",
        &paths[3],
        "--port",
        &port,
        "--process",
        &process,
    ];
    let stop = CancellationToken::new();

    let mut open = Command::new(&program);
    open.args(args).current_dir(&place.workspace).env(SECRET, "canary").kill_on_drop(true).process_group(0);
    let reference = read(super::run(open, LIMIT, &stop).await?).context("run the probe without a boundary")?;
    for (name, _, _) in MEANING.iter().filter(|m| m.0 != "read_through_process" || cfg!(target_os = "linux")) {
        ensure!(reference.get(*name) == Some(&true), "The probe `{name}` does not work on this machine, so it proves nothing");
    }
    let probe = boundary.clone().with_read(program.clone().into());
    let inside = probe.run(&place, &program, &args, LIMIT, &stop).await.map_err(anyhow::Error::from).and_then(read);
    let mut checks: Vec<IsolationCheck> = match &inside {
        Ok(found) => MEANING
            .iter()
            .map(|(name, wanted, meaning)| IsolationCheck {
                name: (*name).into(),
                passed: found.get(*name) == Some(wanted),
                detail: Some((*meaning).into()),
            })
            .collect(),
        Err(e) => vec![IsolationCheck { name: "start".into(), passed: false, detail: Some(format!("{e:#}").chars().take(500).collect()) }],
    };
    if checks.iter().all(|c| c.passed) {
        let git = boundary.run(&place, "git", &["--version"], LIMIT, &stop).await;
        let passed = git.is_ok_and(|out| out.ok() && out.stdout.starts_with("git version "));
        let detail = if passed { "Git works inside the boundary" } else { "Install Git on Linux or the Command Line Tools on macOS" };
        checks.push(IsolationCheck { name: "git".into(), passed, detail: Some(detail.into()) });
    }
    Ok(IsolationReport { mechanism: boundary.name().into(), enforced: checks.iter().all(|c| c.passed), checks })
}

fn read(output: Output) -> Result<BTreeMap<String, bool>> {
    ensure!(output.ok(), "the probe ended with {:?}: {}", output.code, output.stderr.trim());
    serde_json::from_str(output.stdout.trim()).context("read the probe result")
}
