//! No Windows probe may register a machine, write a service or claim work
//! until Windows worker qualification and capability negotiation are ready.
#![cfg(windows)]

use std::process::Command;

#[test]
fn service_removal_is_disabled_even_with_an_explicit_home() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path().join("another-node");
    for artifacts in [false, true] {
        let mut command = Command::new(env!("CARGO_BIN_EXE_awf-runtime"));
        if artifacts {
            command.arg("--artifacts-only");
        }
        // No PowerShell executable is available under this synthetic root.
        // Refusal must happen before looking up or changing a scheduled task.
        let result = command.env("SystemRoot", root.path()).arg("--home").arg(&home).args(["service", "uninstall"]).output().unwrap();
        assert!(!result.status.success());
        assert!(String::from_utf8_lossy(&result.stderr).contains("Service removal is disabled in the Windows preview"));
        assert!(!home.exists());
    }
}

#[test]
fn unsupported_work_stops_before_opening_the_node_directory() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path().join("node");
    let workspace = "00000000-0000-7000-8000-000000000001";
    for args in [
        vec!["run", "--once"],
        vec!["service", "install"],
        vec!["pair", "--workspace", workspace, "--name", "example"],
        vec!["up", "--workspace", workspace, "--foreground"],
        vec!["up", "--workspace", workspace, "--background"],
    ] {
        let result = Command::new(env!("CARGO_BIN_EXE_awf-runtime")).arg("--home").arg(&home).arg("--artifacts-only").args(args).output().unwrap();
        assert!(!result.status.success());
        assert!(String::from_utf8_lossy(&result.stderr).contains("native process isolation"));
        assert!(!home.exists());
    }
}
