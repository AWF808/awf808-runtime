//! One paired execution node.

mod up;

use anyhow::{Context, Result, ensure};
use awf_runtime::{
    harnesses::{codex, external::Workers},
    node::{
        Withdrawn,
        config::Settings,
        control,
        identity::{self, Lock, Pairing, Registration},
        service,
    },
    sandbox::{self, Sandbox, probe},
    telemetry,
};
use clap::{Parser, Subcommand};
use uuid::Uuid;

mod doctor;

#[derive(Parser)]
#[command(version, about = "Run AWF808 worker sessions on this machine")]
struct Program {
    #[command(flatten)]
    settings: Settings,
    /// Write machine-readable diagnostics to standard error, and the request of
    /// `pair` as one line of JSON to standard output.
    #[arg(long)]
    json: bool,
    /// Request the artifact-only Windows profile. Native work remains disabled in this preview.
    #[cfg(windows)]
    #[arg(long)]
    artifacts_only: bool,
    #[command(subcommand)]
    action: Action,
}

#[derive(Subcommand)]
enum Action {
    /// Check this computer, sign in, pair once and start or reconnect.
    Up(up::Options),
    /// Stop accepting new work and let current sessions finish.
    Down {
        /// Wait for the worker to stop before returning.
        #[arg(long)]
        wait: bool,
    },
    /// Forget a withdrawn registration. Revoke the node in Execution Nodes first.
    Remove {
        /// Confirm the ID of the node to remove.
        #[arg(long)]
        confirm: Option<Uuid>,
    },
    /// Ask to join a workspace and wait until its admin approves the shown code.
    Pair {
        /// Address of the service. AWF808 Cloud unless you were told otherwise.
        #[arg(long, env = "AWF_CORE_URL", default_value = "https://app.awf808.com/runtime")]
        core: String,
        #[arg(long)]
        workspace: Uuid,
        #[arg(long)]
        name: String,
        /// Replace the stored registration after a successful pairing.
        #[arg(long)]
        replace: bool,
    },
    /// Test this node's isolation before offering any capacity.
    Check,
    /// Diagnose the service, workspace connection, isolation and Codex sign-in.
    Doctor,
    /// Show recent attempt events without private details.
    Logs {
        #[arg(long, default_value_t = 25, value_parser = clap::value_parser!(u16).range(1..=500))]
        limit: u16,
    },
    /// Reconnect and serve the registered workspace.
    Run {
        /// Poll once and wait for that batch of sessions to finish.
        #[arg(long)]
        once: bool,
        /// Started by a service manager. A withdrawn registration ends it for good.
        #[arg(long, hide = true)]
        service: bool,
    },
    /// Sign in to Codex for this node. The sign-in stays on this computer.
    Login {
        /// Show a code to enter on another device
        #[arg(long)]
        device_auth: bool,
    },
    /// Show the registration, configured harnesses, isolation and service.
    Status,
    /// Show local task count and recent workspace contact as JSON.
    Activity,
    /// Keep this node running in the background and after a restart.
    Service {
        #[command(subcommand)]
        action: Service,
    },
    #[cfg(not(windows))]
    #[command(hide = true)]
    Probe(probe::Attempts),
}

#[derive(Subcommand)]
enum Service {
    /// Start now and with each sign-in to this computer. Run it again after an update
    Install,
    /// Stop and remove the service. The registration and the sign-in stay
    Uninstall,
    /// Start again, for example after a new Codex sign-in
    Restart,
}

/// What a person needs before work can run here.
async fn status(settings: &Settings, layout: &awf_runtime::node::config::Layout, json: bool) -> Result<()> {
    let registration = Registration::load(layout)?;
    let codex = codex::capability(settings, layout, registration.as_ref()).await;
    let workers = Workers::load(settings, layout).await?;
    let harnesses: Vec<_> = workers.capabilities().collect();
    let isolation = isolation(settings, layout).await;
    let detail = |failed: Option<String>| failed.map_or("ready".to_owned(), |why| format!("not ready. {why}"));
    let codex_detail = detail((!codex.ready).then(|| codex.detail.unwrap_or_default()));
    let isolation_detail = match &isolation {
        Ok((_, report)) if report.enforced => detail(None),
        #[cfg(windows)]
        Ok(_) => detail(Some(sandbox::BLOCKER.into())),
        #[cfg(not(windows))]
        Ok(_) => detail(Some("Run `awf-runtime check` for the failed checks".into())),
        Err(e) => detail(Some(e.to_string())),
    };
    let paused = registration.as_ref().map(|node| control::paused(layout, node)).transpose()?.unwrap_or(false);
    let (running, active) = control::activity(layout)?;
    let startup = if paused { "Paused until awf-runtime up, including across restarts." } else { service::startup(layout) };
    if json {
        let node = registration
            .as_ref()
            .map(|r| serde_json::json!({"node_id": r.node_id, "name": r.name, "workspace_id": r.workspace_id, "address": r.core}));
        let shown = serde_json::json!({"version": awf_runtime::VERSION, "node": node, "codex": codex_detail, "harnesses": harnesses, "isolation": isolation_detail, "service": service::state(), "running": running, "active_sessions": active, "paused": paused, "startup": startup});
        println!("{}", serde_json::to_string_pretty(&shown)?);
        return Ok(());
    }
    println!("Version    {}", awf_runtime::VERSION);
    match registration {
        Some(known) => println!("Node       {} in workspace {}\nAddress    {}", known.name, known.workspace_id, known.core),
        None => println!("Node       not paired. Choose Connect node in AWF808 Cloud"),
    }
    println!(
        "Runtime    {} ({active} active sessions)",
        if paused {
            "paused"
        } else if running {
            "running"
        } else {
            "stopped"
        }
    );
    println!("Codex      {codex_detail}");
    for worker in harnesses {
        println!(
            "{:10} {}. {}",
            worker.harness,
            worker.models.first().map_or("no model", |m| m.model.as_str()),
            detail((!worker.ready).then(|| worker.detail.clone().unwrap_or_default()))
        );
    }
    println!("Isolation  {isolation_detail}\nService    {}\nStartup    {startup}", service::state());
    Ok(())
}

async fn isolation(
    settings: &Settings,
    layout: &awf_runtime::node::config::Layout,
) -> Result<(Sandbox, awf_runtime::client::types::IsolationReport)> {
    let mut reads = sandbox::tool_folders();
    reads.extend(settings.sandbox_read.iter().cloned());
    let boundary = Sandbox::detect(reads).map_err(anyhow::Error::msg)?;
    let report = probe::test(layout, &boundary).await?;
    Ok((boundary, report))
}

#[tokio::main]
async fn main() -> Result<()> {
    let Program {
        settings,
        action,
        json,
        #[cfg(windows)]
        artifacts_only,
    } = Program::parse();
    #[cfg(not(windows))]
    if let Action::Probe(attempts) = action {
        println!("{}", serde_json::to_string(&probe::attempt(&attempts))?);
        return Ok(());
    }
    telemetry::start(json);
    if let Action::Service { action: Service::Uninstall } = action {
        // It works without the folder of the node, so that a removal never depends on it.
        println!("{}", if service::uninstall()? { "Removed the service. The registration stays" } else { "There is no service" });
        return Ok(());
    }
    #[cfg(windows)]
    if matches!(action, Action::Up(_) | Action::Pair { .. } | Action::Run { .. } | Action::Service { action: Service::Install }) {
        sandbox::require_native_worker()?;
        ensure!(artifacts_only, "Windows supports artifacts only. Choose a team without shell tasks and pass --artifacts-only before the command");
    }
    let layout = settings.layout()?;
    #[cfg(windows)]
    if matches!(action, Action::Pair { .. } | Action::Service { action: Service::Install }) {
        ensure!(isolation(&settings, &layout).await?.1.enforced, "The Windows artifact checks failed");
        let capability = codex::capability(&settings, &layout, None).await;
        ensure!(capability.ready, "{}", capability.detail.unwrap_or_else(|| "Check the Codex sign-in".into()));
    }
    match action {
        Action::Activity => {
            println!("{}", control::desktop(&layout)?);
            return Ok(());
        }
        Action::Down { wait } => return control::down(&layout, wait).await,
        Action::Remove { confirm } => return control::remove(&layout, settings.private_network, confirm).await,
        Action::Up(options) => return up::start(settings, layout, options).await,
        Action::Status => return status(&settings, &layout, json).await,
        Action::Doctor => return doctor::run(&settings, &layout, json).await,
        Action::Logs { limit } => return doctor::logs(&layout, limit.into(), json),
        Action::Login { device_auth } => {
            codex::sign_in(&settings, &layout, device_auth).await?;
            let shown = codex::capability(&settings, &layout, None).await;
            ensure!(shown.ready, "Codex is signed in but not ready. {}", shown.detail.unwrap_or_default());
            println!("Codex is ready on this node{}", if service::restart()? { ". The service uses the new sign-in" } else { "" });
            return Ok(());
        }
        Action::Service { action: Service::Install } => {
            let known = Registration::load(&layout)?.context("Pair this node first with `awf-runtime pair`")?;
            let file = service::install(&settings, &layout)?;
            println!("{} runs in the background now. The service is {}", known.name, file.display());
            println!("{}", service::startup(&layout));
            return Ok(());
        }
        Action::Service { action: Service::Restart } => {
            ensure!(service::restart()?, "There is no service. Run `awf-runtime service install`");
            return Ok(());
        }
        _ => {}
    }
    let _lock = Lock::acquire(&layout.lock())?;
    if let Action::Pair { core, workspace, name, replace } = action {
        awf_runtime::execution::link::check_address(&core, settings.private_network)?;
        let request = Pairing { core: &core, workspace_id: workspace, name: &name, replace };
        let registration = identity::pair(&layout, request, |asked, machine| {
            if json {
                let request = serde_json::json!({"id": asked.id, "code": asked.code, "machine": machine, "expires_at": asked.expires_at});
                println!("{request}");
            } else {
                println!(
                    "Request {}\nWorkspace {workspace}\nNode {name}\nMachine {machine}\nCode {}\nExpires {}",
                    asked.id, asked.code, asked.expires_at
                );
                println!("In Execution Nodes, compare the machine and workspace, choose the teams and confirm this code within ten minutes.");
            }
        })
        .await?;
        if json {
            println!("{}", serde_json::json!({"node_id": registration.node_id, "name": registration.name}));
        } else {
            println!("Paired {} as {}", registration.name, registration.node_id);
        }
        return Ok(());
    }
    let (boundary, isolation) = isolation(&settings, &layout).await?;
    if matches!(action, Action::Check) || !isolation.enforced {
        println!("{}", serde_json::to_string_pretty(&isolation)?);
    }
    ensure!(isolation.enforced, "This node cannot isolate its commands. Correct the failed checks before running work");
    if let Action::Run { once, service } = action {
        let registration = Registration::load(&layout)?.context("Pair this node first with `awf-runtime pair`")?;
        let ended = awf_runtime::node::serve(settings, layout, registration, boundary, isolation, once).await;
        if service && ended.as_ref().is_err_and(|e| e.is::<Withdrawn>()) {
            tracing::error!(error = ?ended.err(), "this node was withdrawn and stays stopped");
            return Ok(());
        }
        ended?;
    }
    Ok(())
}
