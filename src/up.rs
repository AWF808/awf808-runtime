//! Guided setup. Every durable step is reusable after a terminal disconnect.
use anyhow::{Context, Result, ensure};
use awf_runtime::{
    client::types::PairingRequested,
    execution::link::check_address,
    harnesses::{codex, external::Workers},
    node::{
        config::{Layout, Settings, write_private},
        control,
        identity::{self, Lock, Pairing, Registration},
        service,
    },
};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{self, IsTerminal, Write},
};
use uuid::Uuid;

#[derive(clap::Args)]
pub struct Options {
    /// Use this address instead of AWF808 Cloud on first connection.
    #[arg(long, env = "AWF_CORE_URL")]
    core: Option<String>,
    /// Workspace ID from Execution Nodes. Asked on first use if omitted.
    #[arg(long)]
    workspace: Option<Uuid>,
    /// Name shown to the workspace administrator.
    #[arg(long)]
    name: Option<String>,
    /// Sign in on another device if Codex needs a login.
    #[arg(long)]
    device_auth: bool,
    /// Start the user service and enable automatic startup.
    #[arg(long, conflicts_with = "foreground")]
    background: bool,
    /// Keep the worker attached to this terminal.
    #[arg(long)]
    foreground: bool,
}

impl Options {
    fn check(&self, core: &str, workspace: Uuid, name: &str) -> Result<()> {
        ensure!(
            self.core.as_ref().is_none_or(|c| c.trim_end_matches('/') == core.trim_end_matches('/'))
                && self.workspace.is_none_or(|id| id == workspace)
                && self.name.as_deref().is_none_or(|n| n == name),
            "This folder belongs to {name} in workspace {workspace} at {core}. Use its settings or a separate AWF_RUNTIME_HOME"
        );
        Ok(())
    }
}

fn ask(question: &str) -> Result<String> {
    ensure!(io::stdin().is_terminal(), "A terminal is required. {question}");
    print!("{question} ");
    io::stdout().flush()?;
    let mut line = String::new();
    ensure!(io::stdin().read_line(&mut line)? > 0, "Input ended. Run awf-runtime up again to continue");
    Ok(line.trim().into())
}

fn yes(question: &str) -> Result<bool> {
    Ok(matches!(ask(question)?.to_lowercase().as_str(), "yes" | "y"))
}

#[derive(Serialize, Deserialize)]
struct Pending {
    core: String,
    workspace: Uuid,
    name: String,
    machine: String,
    asked: PairingRequested,
}

async fn register(layout: &Layout, opts: &Options, private: bool) -> Result<Registration> {
    let machine = identity::machine(layout)?;
    let file = layout.home.join("pairing.json");
    let pending = if file.try_exists()? { Some(serde_json::from_slice::<Pending>(&fs::read(&file)?)?) } else { None };
    let pending = if let Some(pending) = pending.filter(|p| p.asked.expires_at > chrono::Utc::now()) {
        check_address(&pending.core, private)?;
        opts.check(&pending.core, pending.workspace, &pending.name)?;
        ensure!(pending.machine == machine, "Pairing belongs to another machine. Wait for its code to expire");
        pending
    } else {
        let core = opts.core.clone().unwrap_or_else(|| "https://app.awf808.com/runtime".into());
        check_address(&core, private)?;
        let workspace = match opts.workspace {
            Some(id) => id,
            None => ask("Workspace ID from Execution Nodes → Connect node (--workspace):")?.parse().context("Enter the workspace UUID")?,
        };
        let name = opts.name.clone().unwrap_or_else(|| machine.clone());
        ensure!(!name.trim().is_empty() && !name.chars().any(char::is_control), "Use a printable node name");
        let asked = identity::begin(&Pairing { core: &core, workspace_id: workspace, name: &name, replace: false }, &machine).await?;
        let pending = Pending { core, workspace, name, machine, asked };
        write_private(&file, &serde_json::to_vec(&pending)?)?;
        pending
    };
    let Pending { core, workspace, name, machine, asked } = pending;
    println!(
        "Address {core}\nWorkspace {workspace}\nNode {name}\nMachine {machine}\nRequest {}\nCode {}\nExpires {}",
        asked.id, asked.code, asked.expires_at
    );
    println!("In a browser on any device, open Execution Nodes. Compare the workspace and machine, choose permitted teams and confirm this code.");
    io::stdout().flush()?;
    let request = Pairing { core: &core, workspace_id: workspace, name: &name, replace: false };
    let result = identity::complete(layout, request, asked).await;
    fs::remove_file(file)?;
    result
}

pub async fn start(mut settings: Settings, layout: Layout, opts: Options) -> Result<()> {
    let lock = Lock::try_acquire(&layout.lock())?;
    let known = Registration::load(&layout)?;
    if let Some(node) = &known {
        check_address(&node.core, settings.private_network)?;
        opts.check(&node.core, node.workspace_id, &node.name)?;
        println!("Using {} ({}) in workspace {}", node.name, node.node_id, node.workspace_id);
        if lock.is_none() {
            ensure!(!control::paused(&layout, node)?, "The Runtime is finishing work. Run awf-runtime down --wait, then up again");
            println!("This Runtime is already in use. Check Execution Nodes for its connection.");
            return Ok(());
        }
    }
    let lock = lock.context("Another Runtime is setting up this folder. Wait for it to finish")?;
    let (boundary, report) = super::isolation(&settings, &layout).await?;
    ensure!(report.enforced, "Isolation failed. Run awf-runtime check and fix failed checks before continuing");
    settings.without_codex |= !opts.foreground && service::without_codex(&layout).unwrap_or(false);
    if settings.without_codex {
        let workers = Workers::load(&settings, &layout).await?;
        let ready: Vec<_> = workers.capabilities().filter(|w| w.ready).map(|w| w.harness.to_string()).collect();
        ensure!(!ready.is_empty(), "No harness is ready. Configure one in harnesses.json, then check awf-runtime status");
        println!("{} can receive authorized task text and files. Tasks use the account you configured and may incur charges.", ready.join(", "));
    } else {
        println!("Codex can receive authorized task text and files. Tasks use your account and may incur charges.");
        let mut capability = codex::capability(&settings, &layout, known.as_ref()).await;
        if !capability.ready {
            println!("{}", capability.detail.as_deref().unwrap_or("Codex is unavailable"));
            ensure!(opts.device_auth || yes("Sign in to Codex on another device? [y/N]")?, "Run awf-runtime login then up to continue");
            codex::sign_in(&settings, &layout, true).await?;
            capability = codex::capability(&settings, &layout, known.as_ref()).await;
            ensure!(capability.ready, "Codex is not ready. {}", capability.detail.unwrap_or_default());
        }
    }
    let node = match known {
        Some(node) => node,
        None => register(&layout, &opts, settings.private_network).await?,
    };
    println!("Paired {} as {}. Review the permitted teams in Execution Nodes.", node.name, node.node_id);
    let installed = !opts.foreground && service::installed_for(&layout)?;
    let background = !opts.foreground && (installed || opts.background || yes("Start in the background at sign-in? [y/N, otherwise run here]")?);
    control::resume(&layout, &node)?;
    if background {
        drop(lock);
        if installed {
            ensure!(service::restart()?, "Service was removed. Run awf-runtime up again");
        } else {
            service::install(&settings, &layout)?;
        }
        println!("Service started. Check awf-runtime status and confirm the node is online in Execution Nodes.");
        println!("{}", service::startup(&layout));
        return Ok(());
    }
    println!("Serving in this terminal until disconnect or Ctrl+C. Use up --background for automatic startup.");
    awf_runtime::node::serve(settings, layout, node, boundary, report, false).await
}
