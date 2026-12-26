//! Containment for commands that untrusted work runs.
//!
//! A command may read the system and its own workspace, write its workspace
//! and temporary folder, and reach nothing else: no other file, no network, no
//! credential. [`probe`] tries to break each of these limits on this machine,
//! and a node that fails is not eligible for any work.

mod linux;
mod macos;
pub mod probe;
mod windows;

use rustix::process::{Pid, Signal, kill_process_group};
use std::{
    path::{Path, PathBuf},
    process::Stdio,
    time::Duration,
};
use tokio::{
    io::{AsyncRead, AsyncReadExt},
    process::{Child, Command},
};
use tokio_util::sync::CancellationToken;

/// Output kept from each stream of a command. The rest is read and dropped.
const KEPT: usize = 256 << 10;

/// The folders of one attempt that a command may write.
#[derive(Clone, Debug)]
pub struct Place {
    pub workspace: PathBuf,
    pub temp: PathBuf,
}

#[derive(Clone, Debug)]
pub struct Sandbox {
    mechanism: Mechanism,
    reads: Vec<PathBuf>,
}

#[derive(Clone, Debug)]
enum Mechanism {
    Seatbelt,
    Bubblewrap(PathBuf),
}

#[derive(Debug)]
pub struct Output {
    /// Absent when a signal or the time limit ended the command.
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    pub timed_out: bool,
}

impl Output {
    pub fn ok(&self) -> bool {
        self.code == Some(0)
    }
}

impl Sandbox {
    /// Finds the mechanism of this platform, or says why there is none.
    pub fn detect(reads: Vec<PathBuf>) -> Result<Sandbox, String> {
        let mechanism = match std::env::consts::OS {
            "macos" => macos::find(),
            "linux" => linux::find(),
            "windows" => windows::find(),
            other => Err(format!("this release has no containment for {other}")),
        }?;
        Ok(Sandbox { mechanism, reads })
    }

    pub fn name(&self) -> &'static str {
        match self.mechanism {
            Mechanism::Seatbelt => "seatbelt",
            Mechanism::Bubblewrap(_) => "bubblewrap",
        }
    }

    pub fn with_read(mut self, path: PathBuf) -> Sandbox {
        self.reads.push(path);
        self
    }

    /// Prepares a contained command with a fixed environment.
    pub fn command(&self, place: &Place, program: &str, args: &[&str]) -> Command {
        let mut line: Vec<String> = ["/bin/sh", "-c", LIMITS, "sh", program].map(String::from).to_vec();
        line.extend(args.iter().map(|a| a.to_string()));
        let mut command = match &self.mechanism {
            Mechanism::Seatbelt => macos::command(place, &self.reads, &line),
            Mechanism::Bubblewrap(program) => linux::command(program, place, &self.reads, &line),
        };
        command.current_dir(&place.workspace).process_group(0).kill_on_drop(true);
        command
    }

    /// Runs one command to its end, the time limit or `stop`.
    pub async fn run(&self, place: &Place, program: &str, args: &[&str], limit: Duration, stop: &CancellationToken) -> std::io::Result<Output> {
        run(self.command(place, program, args), limit, stop).await
    }
}

/// Limits that every command inherits before it starts: ten minutes of
/// processor time, 512 MiB for one file, 1024 open files and no core dumps.
const LIMITS: &str = "ulimit -t 600 && ulimit -f 1048576 && ulimit -n 1024 && ulimit -c 0 && exec \"$@\"";

/// Variables a contained command receives. Nothing is inherited.
fn environment(place: &Place) -> Vec<(&'static str, String)> {
    let temp = place.temp.display().to_string();
    vec![
        ("PATH", search_path()),
        ("HOME", temp.clone()),
        ("TMPDIR", temp),
        ("LANG", "C.UTF-8".into()),
        ("GIT_CONFIG_NOSYSTEM", "1".into()),
        ("GIT_CONFIG_GLOBAL", "/dev/null".into()),
        ("GIT_TERMINAL_PROMPT", "0".into()),
        ("GIT_AUTHOR_NAME", "AWF808 worker".into()),
        ("GIT_AUTHOR_EMAIL", "worker@awf808.invalid".into()),
        ("GIT_COMMITTER_NAME", "AWF808 worker".into()),
        ("GIT_COMMITTER_EMAIL", "worker@awf808.invalid".into()),
    ]
}

/// Folders searched for programs, with the real developer tools before the
/// macOS stand-ins that need files outside the boundary.
pub fn search_path() -> String {
    let known = ["/Library/Developer/CommandLineTools/usr/bin", "/opt/homebrew/bin", "/usr/local/bin", "/usr/bin", "/bin"];
    known.into_iter().filter(|p| Path::new(p).is_dir()).collect::<Vec<_>>().join(":")
}

/// Further system folders with development tools, where they exist.
pub fn tool_folders() -> Vec<PathBuf> {
    let known: &[&str] = if cfg!(target_os = "macos") { &["/Library/Developer/CommandLineTools"] } else { &[] };
    known.iter().map(PathBuf::from).filter(|p| p.is_dir()).collect()
}

/// Runs a prepared command in its own process group and leaves none of the group behind.
pub async fn run(mut command: Command, limit: Duration, stop: &CancellationToken) -> std::io::Result<Output> {
    let mut child = command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()?;
    let group = Group::of(&child);
    let (out, err) = (child.stdout.take(), child.stderr.take());
    let work = async {
        let (stdout, stderr, status) = tokio::join!(keep(out), keep(err), child.wait());
        status.map(|status| (stdout, stderr, status))
    };
    let ended = tokio::select! {
        ended = tokio::time::timeout(limit, work) => ended,
        () = stop.cancelled() => {
            return Err(std::io::Error::new(std::io::ErrorKind::Interrupted, "the attempt was stopped"));
        }
    };
    drop(group);
    match ended {
        Ok(done) => done.map(|(stdout, stderr, status)| Output { code: status.code(), stdout, stderr, timed_out: false }),
        Err(_) => Ok(Output { code: None, stdout: String::new(), stderr: format!("stopped after {} seconds", limit.as_secs()), timed_out: true }),
    }
}

async fn keep(stream: Option<impl AsyncRead + Unpin>) -> String {
    let Some(mut stream) = stream else { return String::new() };
    let (mut kept, mut part) = (Vec::new(), vec![0u8; 16 << 10]);
    while let Ok(read @ 1..) = stream.read(&mut part).await {
        let room = KEPT.saturating_sub(kept.len()).min(read);
        kept.extend_from_slice(&part[..room]);
    }
    String::from_utf8_lossy(&kept).into_owned()
}

/// A process group started by this Runtime.
#[derive(Debug)]
pub struct Group(Option<Pid>);

impl Group {
    pub fn of(child: &Child) -> Group {
        Group(child.id().and_then(|id| Pid::from_raw(id.cast_signed())))
    }

    /// Ends every process that is still in the group.
    pub fn kill(&self) {
        if let Some(leader) = self.0 {
            let _ = kill_process_group(leader, Signal::KILL);
        }
    }
}

// Cancellation can drop the entire command future, including during a lease loss.
impl Drop for Group {
    fn drop(&mut self) {
        self.kill();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place() -> (tempfile::TempDir, Place) {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().canonicalize().unwrap();
        let place = Place { workspace: path.join("workspace"), temp: path.join("temp") };
        std::fs::create_dir_all(&place.workspace).unwrap();
        std::fs::create_dir_all(&place.temp).unwrap();
        (root, place)
    }

    #[tokio::test]
    async fn a_time_limit_ends_the_command_and_its_children() {
        let (_root, place) = place();
        let sandbox = match Sandbox::detect(tool_folders()) {
            Ok(sandbox) => sandbox,
            Err(why) => return eprintln!("skipped: {why}"),
        };
        let stop = CancellationToken::new();
        let limit = Duration::from_millis(400);
        // The child would write the file one second after its parent was stopped.
        let script = "(sleep 1; echo late > late) & sleep 30";
        let output = sandbox.run(&place, "/bin/sh", &["-c", script], limit, &stop).await.unwrap();
        assert!(output.timed_out);
        tokio::time::sleep(Duration::from_millis(1300)).await;
        assert!(!place.workspace.join("late").exists(), "a child outlived its command");
    }

    #[tokio::test]
    async fn output_is_bounded_and_the_result_is_kept() {
        let (_root, place) = place();
        let Ok(sandbox) = Sandbox::detect(tool_folders()) else { return };
        let stop = CancellationToken::new();
        let script = "yes | head -c 1000000; echo problem >&2; exit 7";
        let output = sandbox.run(&place, "/bin/sh", &["-c", script], Duration::from_secs(20), &stop).await.unwrap();
        assert_eq!((output.code, output.stdout.len(), output.stderr.as_str()), (Some(7), KEPT, "problem\n"));
    }
}
