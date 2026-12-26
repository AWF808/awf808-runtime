//! Linux: a new set of namespaces through Bubblewrap.
//!
//! The command sees an otherwise empty file system. It has no `/proc`, because
//! the process table of the container would lead back to the Runtime's files.

use super::{Mechanism, Place, environment};
use std::path::{Path, PathBuf};
use tokio::process::Command;

const PROGRAMS: [&str; 2] = ["/usr/bin/bwrap", "/usr/local/bin/bwrap"];

pub fn find() -> Result<Mechanism, String> {
    let found = PROGRAMS.iter().map(PathBuf::from).find(|p| p.is_file() && rustix::fs::access(p, rustix::fs::Access::EXEC_OK).is_ok());
    found.map(Mechanism::Bubblewrap).ok_or_else(|| "Install Bubblewrap (`bwrap`) in /usr/bin or /usr/local/bin, then run `awf-runtime check`".into())
}

pub fn command(program: &Path, place: &Place, reads: &[PathBuf], line: &[String]) -> Command {
    let mut command = Command::new(program);
    // Network, processes, users, host name and shared memory are all new and empty.
    command.args(["--unshare-all", "--die-with-parent", "--new-session", "--cap-drop", "ALL", "--clearenv"]);
    for folder in ["/usr", "/bin", "/sbin", "/lib", "/lib64", "/etc/alternatives", "/etc/ld.so.cache"] {
        command.args(["--ro-bind-try", folder, folder]);
    }
    command.args(["--dev", "/dev", "--tmpfs", "/tmp"]);
    for path in reads {
        command.arg("--ro-bind-try").arg(path).arg(path);
    }
    for path in [&place.workspace, &place.temp] {
        command.arg("--bind").arg(path).arg(path);
    }
    // Bubblewrap creates the parents of bind mounts on its own filesystem.
    // Only the two explicitly bound attempt directories may remain writable.
    command.args(["--remount-ro", "/", "--remount-ro", "/tmp"]);
    for (name, value) in environment(place) {
        command.arg("--setenv").arg(name).arg(value);
    }
    command.arg("--chdir").arg(&place.workspace).arg("--").args(line).env_clear();
    command
}
