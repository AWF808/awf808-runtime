//! The Windows worker is a current-user logon task. It does not require
//! elevation, store a password or run after this user signs out.
use super::config::{Layout, Settings};
use anyhow::{Context, Result, ensure};
use std::{
    env,
    path::{Path, PathBuf},
    process::Command,
};

fn powershell() -> Result<Command> {
    let root = env::var_os("SystemRoot").context("Missing SystemRoot")?;
    let mut command = Command::new(PathBuf::from(root).join(r"System32\WindowsPowerShell\v1.0\powershell.exe"));
    command.args(["-NoLogo", "-NoProfile", "-NonInteractive", "-Command"]);
    Ok(command)
}

/// An inherited, private user directory is required before storing sign-in
/// or registration. Do not silently change permissions of an existing path.
pub(super) fn check_private(path: &Path) -> Result<()> {
    let check = powershell()?
        .env("AWF_CHECK_FOLDER", path)
        .arg(
            r#"
$ErrorActionPreference = 'Stop'
$folder = Get-Item -Force -LiteralPath $env:AWF_CHECK_FOLDER
if (!$folder.PSIsContainer -or ($folder.Attributes -band [IO.FileAttributes]::ReparsePoint)) { exit 1 }
$acl = Get-Acl -LiteralPath $folder.FullName
$type = [System.Security.Principal.SecurityIdentifier]
$me = [System.Security.Principal.WindowsIdentity]::GetCurrent().User.Value
if ($acl.GetOwner($type).Value -ne $me) { exit 1 }
$allowed = @($me, 'S-1-5-18', 'S-1-5-32-544', 'S-1-3-0')
$rules = $acl.GetAccessRules($true, $true, $type)
if (!$rules.Count) { exit 1 }
foreach ($rule in $rules) {
    if ($rule.AccessControlType -eq 'Allow' -and $rule.IdentityReference.Value -notin $allowed) { exit 1 }
}
"#,
        )
        .output()
        .context("Check folder permissions with Windows PowerShell")?;
    ensure!(check.status.success(), "Use a private folder owned by your Windows account for {}", path.display());
    Ok(())
}

// The task name and executable are only a discovery hint. They cannot
// establish which Runtime home owns a task. Keep mutations disabled.
const TASK: &str = r#"
$ErrorActionPreference = 'Stop'
$me = [System.Security.Principal.WindowsIdentity]::GetCurrent()
$name = 'AWF808 Runtime ' + $me.User.Value
$task = Get-ScheduledTask -TaskPath '\' -TaskName $name -ErrorAction SilentlyContinue
if ($task -and ($task.Actions.Count -ne 1 -or $task.Actions[0].Execute -ne $env:AWF_PROGRAM)) {
    throw 'A task for another installation already exists'
}
if ($env:AWF_OPERATION -eq 'install') {
    if ($task) { throw 'A Runtime task already exists.' }
    $action = New-ScheduledTaskAction -Execute $env:AWF_PROGRAM -Argument $env:AWF_ARGUMENTS
    $trigger = New-ScheduledTaskTrigger -AtLogOn -User $me.Name
    $user = New-ScheduledTaskPrincipal -UserId $me.Name -LogonType Interactive -RunLevel Limited
    $settings = New-ScheduledTaskSettingsSet -ExecutionTimeLimit ([TimeSpan]::Zero) -MultipleInstances IgnoreNew
    Register-ScheduledTask -TaskName $name -Action $action -Trigger $trigger -Principal $user -Settings $settings | Out-Null
    Start-ScheduledTask -TaskPath '\' -TaskName $name
    exit 0
}
if (!$task) { exit 2 }
switch ($env:AWF_OPERATION) {
    'restart' {
        Stop-ScheduledTask -InputObject $task
        Start-ScheduledTask -InputObject $task
    }
    'status' { if ($task.State -ne 'Running') { exit 3 } }
    default { exit 1 }
}
"#;

fn task(action: &str, arguments: &str) -> Result<i32> {
    let status =
        powershell()?.env("AWF_OPERATION", action).env("AWF_PROGRAM", env::current_exe()?).env("AWF_ARGUMENTS", arguments).arg(TASK).output()?.status;
    let code = status.code().context("Windows Task Scheduler did not respond")?;
    ensure!(matches!(code, 0 | 2 | 3), "Windows Task Scheduler could not {action} the AWF808 Runtime task");
    Ok(code)
}

pub fn install(settings: &Settings, layout: &Layout) -> Result<PathBuf> {
    crate::sandbox::require_native_worker()?;
    ensure!(
        settings.codex_account.is_none() && settings.codex_home.is_none(),
        "Use the default dedicated Codex home and account for background operation"
    );
    let program = settings.codex_executable()?;
    let values = [&layout.home, &program].map(|p| p.to_str().unwrap_or(""));
    ensure!(values.iter().all(|s| !s.is_empty() && !s.contains(['"', '%']) && !s.chars().any(char::is_control)), "Unsupported Windows service path");
    let args = format!(
        r#"--home "{}" --codex-program "{}" --capacity {} --attempt-minutes {} --artifacts-only run --service"#,
        values[0], values[1], settings.capacity, settings.attempt_minutes
    );
    ensure!(task("install", &args)? == 0, "Check Windows Task Scheduler");
    Ok("Task Scheduler (at sign-in)".into())
}

pub fn uninstall() -> Result<bool> {
    anyhow::bail!("Service removal is disabled in the Windows preview. This build cannot verify which Runtime home owns a scheduled task.")
}

/// A task carries no proof of the Runtime home it serves. Never adopt one.
pub fn installed_for(_: &Layout) -> Result<bool> {
    ensure!(state() == "not installed", "Cannot verify which Runtime folder the scheduled task serves");
    Ok(false)
}

/// Native Windows installs no worker, so there is no earlier choice to keep.
pub fn without_codex(_: &Layout) -> Result<bool> {
    Ok(false)
}

pub fn startup(_: &Layout) -> &'static str {
    "No background work on native Windows in this preview. Use WSL 2."
}

pub fn restart() -> Result<bool> {
    if state() == "not installed" {
        return Ok(false);
    }
    crate::sandbox::require_native_worker()?;
    Ok(task("restart", "")? == 0)
}

pub fn state() -> &'static str {
    match task("status", "") {
        Ok(0) => "running",
        Ok(2) => "not installed",
        Ok(3) => "installed but not running",
        _ => "cannot check Windows Task Scheduler",
    }
}
