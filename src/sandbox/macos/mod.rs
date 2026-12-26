//! macOS: the system's own Seatbelt policy engine.
//!
//! `sandbox-exec` is deprecated as a public interface. It is still the
//! mechanism that macOS uses for its own services, and the Codex command line
//! relies on it as well. Production workers run in Linux containers.

use super::{Mechanism, Place, environment};
use std::{
    fmt::Write,
    path::{Path, PathBuf},
};
use tokio::process::Command;

const PROGRAM: &str = "/usr/bin/sandbox-exec";

/// Everything is denied that no line below permits, including all networking,
/// inter-process services and the files of other attempts.
const POLICY: &str = r#"(version 1)
(deny default)
(allow process-fork)
(allow process-exec)
(allow signal (target same-sandbox))
(allow process-info* (target same-sandbox))
(allow sysctl-read)
(allow file-read* (literal "/") (subpath "/usr") (subpath "/bin") (subpath "/sbin") (subpath "/System") (subpath "/private/var/db/dyld"))
(allow file-read* (literal "/dev/null") (literal "/dev/zero") (literal "/dev/random") (literal "/dev/urandom") (literal "/private/var/select/sh"))
(allow file-read-metadata (literal "/tmp") (literal "/var") (literal "/etc") (literal "/private") (literal "/private/var") (literal "/private/tmp") (literal "/Library") (literal "/Library/Developer") (literal "/opt"))
(allow file-write-data (literal "/dev/null") (literal "/dev/zero"))
(allow file-read* file-write* (subpath (param "WORKSPACE")) (subpath (param "TEMP")))
"#;

pub fn find() -> Result<Mechanism, String> {
    if !Path::new("/Library/Developer/CommandLineTools/usr/bin/git").is_file() {
        return Err("Install the macOS Command Line Tools with `xcode-select --install`, then run `awf-runtime check`".into());
    }
    if Path::new(PROGRAM).is_file() { Ok(Mechanism::Seatbelt) } else { Err(format!("{PROGRAM} is missing")) }
}

pub fn command(place: &Place, reads: &[PathBuf], line: &[String]) -> Command {
    let mut policy = POLICY.to_owned();
    let mut command = Command::new(PROGRAM);
    let mut define = |name: String, path: &Path| {
        command.arg("-D").arg(format!("{name}={}", path.display()));
    };
    define("WORKSPACE".into(), &place.workspace);
    define("TEMP".into(), &place.temp);
    for (number, path) in reads.iter().enumerate() {
        define(format!("READ{number}"), path);
        let _ = writeln!(policy, "(allow file-read* (subpath (param \"READ{number}\")))");
    }
    // Programs look at the folders above their own, but may not list them.
    for (number, folder) in place.workspace.ancestors().skip(1).enumerate() {
        define(format!("ABOVE{number}"), folder);
        let _ = writeln!(policy, "(allow file-read-metadata (literal (param \"ABOVE{number}\")))");
    }
    command.arg("-p").arg(policy).args(line).env_clear().envs(environment(place));
    command
}
