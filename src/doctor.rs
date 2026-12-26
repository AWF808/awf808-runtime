//! Read-only diagnostics. Do not reconnect, claim work or print private traces.
use anyhow::{Result, ensure};
use awf_runtime::{
    client::INTERFACE_VERSION,
    execution::link,
    harnesses::{codex, external::Workers},
    node::{
        config::{Layout, Settings},
        identity::Registration,
        service,
    },
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::{
    collections::BinaryHeap,
    fs,
    io::{BufRead, BufReader, Read, Seek, SeekFrom},
    time::Duration,
};

#[derive(Serialize)]
struct Check {
    name: &'static str,
    ok: bool,
    message: &'static str,
}

fn service_check(state: &str) -> Check {
    let message = match state {
        "running" => "Running",
        "not installed" => "No service installed. Run `awf-runtime service install` for background work",
        _ => "Service stopped. Run `awf-runtime service restart`, then `awf-runtime doctor`",
    };
    Check { name: "Service", ok: state == "running", message }
}

// Metadata is a public, read-only endpoint. A running node's connection must
// not be displaced by a diagnostic command.
async fn workspace(registration: Option<&Registration>, private: bool) -> Check {
    let failed = |message| Check { name: "Workspace", ok: false, message };
    let Some(node) = registration else {
        return failed("Not paired. Choose Connect node in the dashboard and run the pairing command");
    };
    if link::check_address(&node.core, private).is_err() {
        return failed("Invalid service address. Check the pairing address with your workspace administrator");
    }
    let Ok(http) = link::http(Duration::from_secs(5), None) else {
        return failed("Could not start the network check. Check local TLS settings");
    };
    let url = format!("{}/v1/meta", node.core.trim_end_matches('/'));
    let response = http.get(url).header("api-version", INTERFACE_VERSION).send().await;
    let Ok(mut response) = response else {
        return failed("Workspace unreachable. Check network access and the workspace address");
    };
    if !response.status().is_success() {
        return failed("Workspace service unavailable. Check the service status and try again");
    }
    let mut body = Vec::new();
    loop {
        match response.chunk().await {
            Ok(Some(part)) if body.len() + part.len() <= 65536 => body.extend_from_slice(&part),
            Ok(None) => break,
            _ => return failed("Could not read service metadata. Check the workspace address"),
        }
    }
    let meta = serde_json::from_slice::<serde_json::Value>(&body).unwrap_or_default();
    if meta["interface_version"] != INTERFACE_VERSION {
        return failed("Unexpected service version. Check the address and update Runtime");
    }
    Check { name: "Workspace", ok: true, message: "Service reachable. Check the dashboard for node approval" }
}

/// Only what this person configured. No key, model or client output is shown.
async fn harnesses(settings: &Settings, layout: &Layout, required: bool) -> Option<Check> {
    let check = |ok, message| Some(Check { name: "Harnesses", ok, message });
    let Ok(workers) = Workers::load(settings, layout).await else {
        return check(false, "Check the profiles in harnesses.json and its mode 0600");
    };
    let ready: Vec<_> = workers.capabilities().map(|w| w.ready).collect();
    match (ready.is_empty(), ready.iter().all(|ok| *ok)) {
        (true, _) if required => check(false, "None configured. Add one to harnesses.json or use Codex"),
        (true, _) => None,
        (_, true) => check(true, "Ready"),
        _ => check(false, "A configured harness is unavailable. Run `awf-runtime status` for its reason"),
    }
}

pub async fn run(settings: &Settings, layout: &Layout, json: bool) -> Result<()> {
    let registration = Registration::load(layout)?;
    let node = registration.as_ref();
    let accessible = workspace(node, settings.private_network).await;
    let isolated = super::isolation(settings, layout).await.is_ok_and(|(_, report)| report.enforced);
    let without_codex = settings.without_codex || service::without_codex(layout).unwrap_or(false);
    let provider = codex::capability(settings, layout, node).await;
    let message = if provider.ready {
        "Ready"
    } else if settings.codex_executable().is_err() {
        "Codex executable unavailable. Check AWF_CODEX_PROGRAM and PATH"
    } else if provider.detail.as_deref().is_some_and(|d| d.contains("sign") || d.contains("login") || d.contains("account")) {
        "Sign-in missing, expired or mismatched. Run `awf-runtime login` and check the account"
    } else {
        "Provider unavailable. Check `codex --version` and run `awf-runtime login` to renew access"
    };
    let mut checks = vec![
        service_check(service::state()),
        accessible,
        Check { name: "Isolation", ok: isolated, message: if isolated { "Enforced" } else { "Isolation failed. Run `awf-runtime check`" } },
    ];
    if !without_codex {
        checks.push(Check { name: "Codex", ok: provider.ready, message });
    }
    checks.extend(harnesses(settings, layout, without_codex).await);
    let ready = checks.iter().all(|c| c.ok);
    if json {
        println!("{}", serde_json::json!({"ready": ready, "checks": checks}));
    } else {
        for check in checks {
            println!("{:10} {}", check.name, check.message);
        }
        if ready {
            println!("Background checks passed");
        }
    }
    ensure!(ready, "Some background checks need attention");
    Ok(())
}

// Project only a parsed timestamp and a known event. No free text, paths,
// identifiers, tool arguments or error details can reach the terminal.
#[derive(Deserialize)]
struct Record {
    at: DateTime<Utc>,
    event: String,
}

pub fn logs(layout: &Layout, limit: usize, json: bool) -> Result<()> {
    let mut recent = BinaryHeap::new();
    for entry in fs::read_dir(layout.diagnostics())? {
        let entry = entry?;
        if !entry.file_type()?.is_file() || entry.path().extension().is_none_or(|ext| ext != "jsonl") {
            continue;
        }
        let mut file = match fs::File::open(entry.path()) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            other => other?,
        };
        const WINDOW: u64 = 256 * 1024;
        let start = file.metadata()?.len().saturating_sub(WINDOW);
        file.seek(SeekFrom::Start(start))?;
        let mut lines = BufReader::new(file.take(WINDOW)).split(b'\n');
        if start > 0 {
            lines.next();
        }
        for line in lines {
            let Ok(record) = serde_json::from_slice::<Record>(&line?) else { continue };
            match record.event.as_str() {
                "launched" | "claimed" | "tool" | "tool_refused" | "interrupted" | "ending" | "board" | "board_unrecorded" | "restore_failed"
                | "codex_error" => {}
                _ => continue,
            }
            recent.push(std::cmp::Reverse((record.at, record.event)));
            if recent.len() > limit {
                recent.pop();
            }
        }
    }
    let rows = recent.into_sorted_vec().into_iter().rev().map(|r| r.0);
    if json {
        let data: Vec<_> = rows.map(|(at, event)| serde_json::json!({"at": at,"event":event})).collect();
        println!("{}", serde_json::to_string(&data)?);
    } else if rows.len() == 0 {
        println!("No recent attempt events. Run `awf-runtime doctor` to check the service");
    } else {
        for (at, event) in rows {
            println!("{}  {event}", at.to_rfc3339());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn recovery_advice_tracks_the_service() {
        assert!(service_check("installed but not running").message.contains("service restart"));
        assert!(service_check("not installed").message.contains("service install"));
        assert!(service_check("running").ok);
    }
}
