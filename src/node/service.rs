//! Keeps the node running after the terminal and the browser are closed, and
//! starts it again with the computer. It uses the service manager of the user.
//! Nothing here needs an administrator.

use super::config::{Layout, Settings, codex_path};
use anyhow::{Context, Result, bail, ensure};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

const LABEL: &str = "com.awf808.runtime";
const UNIT: &str = "awf808-runtime.service";

/// What the service manager starts.
struct Plan {
    program: PathBuf,
    environment: Vec<(&'static str, String)>,
    log: PathBuf,
}

impl Plan {
    fn new(settings: &Settings, layout: &Layout) -> Result<Plan> {
        let program = std::env::current_exe()?.canonicalize().context("find this program")?;
        let mut environment = vec![
            ("AWF_RUNTIME_HOME", text(&layout.home)?),
            ("AWF_CODEX_HOME", text(&layout.codex)?),
            ("PATH", text(Path::new(&codex_path()?))?),
            ("AWF_NODE_CAPACITY", settings.capacity.to_string()),
            ("AWF_ATTEMPT_MINUTES", settings.attempt_minutes.to_string()),
        ];
        let codex = settings.codex_executable().unwrap_or_else(|_| settings.codex_program.clone());
        environment.push(("AWF_CODEX_PROGRAM", text(&codex)?));
        if settings.without_codex {
            environment.push(("AWF_WITHOUT_CODEX", "true".into()));
        }
        if let Some(account) = &settings.codex_account {
            environment.push(("AWF_CODEX_ACCOUNT", account.clone()));
        }
        if !settings.sandbox_read.is_empty() {
            let folders = settings.sandbox_read.iter().map(|p| text(p)).collect::<Result<Vec<_>>>()?;
            environment.push(("AWF_SANDBOX_READ", folders.join(":")));
        }
        ensure!(
            environment.iter().all(|(_, value)| !value.chars().any(char::is_control)),
            "A setting contains a line break or another control character"
        );
        Ok(Plan { program, environment, log: layout.home.join("runtime.log") })
    }

    fn plist(&self) -> Result<String> {
        let environment: String =
            self.environment.iter().map(|(key, value)| format!("    <key>{key}</key><string>{}</string>\n", xml(value))).collect();
        let log = xml(&text(&self.log)?);
        Ok(format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key><string>{LABEL}</string>
  <key>ProgramArguments</key><array><string>{}</string><string>run</string><string>--service</string></array>
  <key>EnvironmentVariables</key><dict>
{environment}  </dict>
  <key>RunAtLoad</key><true/>
  <key>KeepAlive</key><dict><key>SuccessfulExit</key><false/></dict>
  <key>ThrottleInterval</key><integer>15</integer>
  <key>ProcessType</key><string>Background</string>
  <key>Umask</key><integer>63</integer>
  <key>StandardErrorPath</key><string>{log}</string>
</dict>
</plist>
"#,
            xml(&text(&self.program)?)
        ))
    }

    fn unit(&self) -> Result<String> {
        let environment: String = self.environment.iter().map(|(key, value)| format!("Environment={}\n", quote(&format!("{key}={value}")))).collect();
        Ok(format!(
            "[Unit]\nDescription=AWF808 execution node\nWants=network-online.target\nAfter=network-online.target\n\n\
             [Service]\nType=exec\n{environment}ExecStart={} run --service\nRestart=on-failure\nRestartSec=15\nKillMode=mixed\n\
             TimeoutStopSec=45\nUMask=0077\nLimitCORE=0\n\n[Install]\nWantedBy=default.target\n",
            quote(&text(&self.program)?).replace('$', "$$")
        ))
    }
}

fn quote(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\"").replace('%', "%%"))
}

fn text(path: &Path) -> Result<String> {
    Ok(path.to_str().with_context(|| format!("{} is not readable text", path.display()))?.to_owned())
}

fn xml(value: &str) -> String {
    value.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

fn ask(program: &str, args: &[&str]) -> Result<Output> {
    Command::new(program).args(args).output().with_context(|| format!("run {program}"))
}

fn must(program: &str, args: &[&str]) -> Result<()> {
    let done = ask(program, args)?;
    ensure!(done.status.success(), "{program} {}: {}", args.join(" "), String::from_utf8_lossy(&done.stderr).trim());
    Ok(())
}

fn home() -> Result<PathBuf> {
    std::env::home_dir().context("find the home folder of this user")
}

fn file() -> Result<PathBuf> {
    match std::env::consts::OS {
        "macos" => Ok(home()?.join(format!("Library/LaunchAgents/{LABEL}.plist"))),
        "linux" => Ok(home()?.join(format!(".config/systemd/user/{UNIT}"))),
        other => bail!("AWF808 Runtime has no service for {other}. Keep `awf-runtime run` open instead"),
    }
}

fn domain() -> String {
    format!("gui/{}", rustix::process::getuid().as_raw())
}

/// A user can have several Runtime homes but only one automatic startup entry.
/// Guided setup must never replace or restart another registration.
pub fn installed_for(layout: &Layout) -> Result<bool> {
    let path = file()?;
    if !path.try_exists()? {
        return Ok(false);
    }
    let content = fs::read_to_string(path)?;
    let home = text(&layout.home)?;
    let matches = if cfg!(target_os = "macos") {
        content.contains(&format!("<key>AWF_RUNTIME_HOME</key><string>{}</string>", xml(&home)))
    } else {
        let assignment = format!("Environment={}", quote(&format!("AWF_RUNTIME_HOME={home}")));
        content.lines().any(|line| line == assignment)
    };
    ensure!(matches, "A service already belongs to a different Runtime folder. Use --foreground for this one");
    Ok(true)
}

/// Whether the installed service of this folder was set up without Codex. A
/// resume from another terminal or the menu then keeps that choice.
pub fn without_codex(layout: &Layout) -> Result<bool> {
    Ok(installed_for(layout)? && fs::read_to_string(file()?)?.contains("AWF_WITHOUT_CODEX"))
}

/// Starts the node now and with every later sign-in to this computer.
pub fn install(settings: &Settings, layout: &Layout) -> Result<PathBuf> {
    let plan = Plan::new(settings, layout)?;
    let file = file()?;
    fs::create_dir_all(file.parent().context("a folder")?)?;
    if cfg!(target_os = "macos") {
        super::config::write_private(&file, plan.plist()?.as_bytes())?;
        let target = format!("{}/{LABEL}", domain());
        // An older version may be loaded. It may also be absent.
        let _ = ask("/bin/launchctl", &["bootout", &target]);
        let mut tries = 0;
        while let Err(e) = must("/bin/launchctl", &["bootstrap", &domain(), &text(&file)?]) {
            // The previous process may still be saving its work.
            tries += 1;
            ensure!(tries < 30, e);
            std::thread::sleep(std::time::Duration::from_secs(1));
        }
    } else {
        must("systemctl", &["--user", "show", "--property=Version"])
            .context("A systemd user manager is required for the service. Use `awf-runtime run` in a terminal if unavailable")?;
        super::config::write_private(&file, plan.unit()?.as_bytes())?;
        must("systemctl", &["--user", "daemon-reload"])?;
        must("systemctl", &["--user", "enable", UNIT])?;
        must("systemctl", &["--user", "restart", UNIT])?;
    }
    Ok(file)
}

/// Stops the node and removes its service. The registration, the sign-in and
/// saved work stay.
pub fn uninstall() -> Result<bool> {
    let file = file()?;
    if !file.exists() {
        return Ok(false);
    }
    if cfg!(target_os = "macos") {
        let _ = ask("/bin/launchctl", &["bootout", &format!("{}/{LABEL}", domain())]);
    } else {
        must("systemctl", &["--user", "disable", "--now", UNIT])?;
    }
    fs::remove_file(&file).with_context(|| format!("remove {}", file.display()))?;
    if cfg!(target_os = "linux") {
        must("systemctl", &["--user", "daemon-reload"])?;
    }
    Ok(true)
}

/// Reads a new sign-in or setting. Says whether there is a service at all.
pub fn restart() -> Result<bool> {
    if !file().is_ok_and(|file| file.exists()) {
        return Ok(false);
    }
    if cfg!(target_os = "macos") {
        must("/bin/launchctl", &["kickstart", "-k", &format!("{}/{LABEL}", domain())])?;
    } else {
        must("systemctl", &["--user", "restart", UNIT])?;
    }
    Ok(true)
}

/// Explain the effective startup policy without changing OS settings.
pub fn startup(layout: &Layout) -> &'static str {
    match installed_for(layout) {
        Ok(false) => return "No automatic startup. Run awf-runtime up --background after pairing.",
        Err(_) => return "Cannot verify a service for this Runtime folder. Check awf-runtime status.",
        Ok(true) => {}
    }
    if cfg!(target_os = "macos") {
        return "At your next macOS sign-in. A LaunchAgent stops at sign-out and cannot start before login.";
    }
    if !ask("systemctl", &["--user", "is-enabled", UNIT]).is_ok_and(|out| out.status.success() && out.stdout == b"enabled\n") {
        return "Automatic startup is unconfirmed. Check systemctl --user is-enabled awf808-runtime.service.";
    }
    let uid = rustix::process::getuid().as_raw().to_string();
    let linger = ask("loginctl", &["show-user", &uid, "--property=Linger", "--value"])
        .ok()
        .filter(|out| out.status.success())
        .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_owned());
    let wsl = fs::read_to_string("/proc/sys/kernel/osrelease").is_ok_and(|os| os.to_lowercase().contains("microsoft"));
    startup_policy(linger.as_deref(), wsl)
}

fn startup_policy(linger: Option<&str>, wsl: bool) -> &'static str {
    match (linger, wsl) {
        (Some("yes"), false) => "At Linux boot, including while signed out. User lingering is enabled.",
        (Some("yes"), true) => "At Linux boot while the WSL 2 distribution runs. Windows startup alone does not start the node.",
        (Some("no"), false) => "At sign-in. Run loginctl enable-linger for startup while signed out.",
        (Some("no"), true) => "At Linux sign-in. For unattended work run loginctl enable-linger and keep the WSL 2 distribution running.",
        _ => "Signed-out startup is unknown. Check loginctl show-user $USER --property=Linger and keep Linux running.",
    }
}

pub fn state() -> &'static str {
    if !file().is_ok_and(|file| file.exists()) {
        return "not installed";
    }
    let running = if cfg!(target_os = "macos") {
        ask("/bin/launchctl", &["print", &format!("{}/{LABEL}", domain())])
            .is_ok_and(|out| String::from_utf8_lossy(&out.stdout).contains("state = running"))
    } else {
        ask("systemctl", &["--user", "is-active", UNIT]).is_ok_and(|out| out.status.success())
    };
    if running { "running" } else { "installed but not running" }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boot_guidance_distinguishes_unknown_lingering_and_wsl() {
        assert!(startup_policy(None, false).contains("unknown"));
        assert!(startup_policy(Some("yes"), false).contains("while signed out"));
        assert!(startup_policy(Some("yes"), true).contains("WSL 2"));
        assert!(startup_policy(Some("no"), true).contains("enable-linger"));
        assert!(startup_policy(Some("no"), false).contains("At sign-in"));
    }

    fn plan() -> Plan {
        Plan {
            program: "/Applications/A & B/awf-runtime".into(),
            environment: vec![("AWF_RUNTIME_HOME", "/home/ada/\"50%\"".into())],
            log: "/home/ada/runtime.log".into(),
        }
    }

    #[test]
    fn a_service_quotes_what_it_was_given() {
        let plist = plan().plist().unwrap();
        assert!(plist.contains("<string>/Applications/A &amp; B/awf-runtime</string><string>run</string>"));
        let unit = plan().unit().unwrap();
        assert!(unit.contains("Environment=\"AWF_RUNTIME_HOME=/home/ada/\\\"50%%\\\"\"\n"), "{unit}");
        assert!(unit.contains("ExecStart=\"/Applications/A & B/awf-runtime\" run --service\n"), "{unit}");
    }

    #[test]
    fn a_service_starts_again_only_after_a_failure() {
        assert!(plan().plist().unwrap().contains("<key>SuccessfulExit</key><false/>"));
        assert!(plan().unit().unwrap().contains("Restart=on-failure\n"));
    }
}
