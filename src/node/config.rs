//! Settings of one node and the folders it owns.

use anyhow::{Context, Result};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    time::Duration,
};

#[derive(Clone, Debug, clap::Args)]
pub struct Settings {
    /// Folder for the registration, scratch space and private diagnostics.
    #[arg(long, env = "AWF_RUNTIME_HOME")]
    pub home: Option<PathBuf>,
    /// Allow plaintext HTTP on a private container network.
    #[arg(long, env = "AWF_PRIVATE_NETWORK")]
    pub private_network: bool,
    /// Sessions this node may run at the same time.
    #[arg(long, env = "AWF_NODE_CAPACITY", default_value_t = 2)]
    pub capacity: i64,
    /// Longest time one attempt may run.
    #[arg(long, env = "AWF_ATTEMPT_MINUTES", default_value_t = 60)]
    pub attempt_minutes: u64,
    /// Codex command line program, 0.179 or later.
    #[arg(long, env = "AWF_CODEX_PROGRAM", default_value = "codex")]
    pub codex_program: PathBuf,
    /// Folder that holds the Codex sign-in. Defaults to a folder of its own,
    /// so that personal Codex settings never reach a worker.
    #[arg(long, env = "AWF_CODEX_HOME")]
    pub codex_home: Option<PathBuf>,
    /// Require this ChatGPT account before sending any task context.
    #[arg(long, env = "AWF_CODEX_ACCOUNT")]
    pub codex_account: Option<String>,
    /// Further folders that isolated commands may read, such as a toolchain.
    #[arg(long = "sandbox-read", env = "AWF_SANDBOX_READ", value_delimiter = ':')]
    pub sandbox_read: Vec<PathBuf>,
    /// Do not offer the Codex harness, even when it is installed.
    #[arg(long, env = "AWF_WITHOUT_CODEX")]
    pub without_codex: bool,
}

/// Everything the node stores, in folders only its own user can open.
#[derive(Clone, Debug)]
pub struct Layout {
    pub home: PathBuf,
    pub codex: PathBuf,
}

impl Settings {
    /// Resolve before changing directory. A service uses the same executable
    /// and an npm wrapper can find its own Node installation on this PATH.
    #[cfg(not(windows))]
    pub fn codex_executable(&self) -> Result<PathBuf> {
        let program = &self.codex_program;
        if program.components().count() > 1 {
            return Ok(std::path::absolute(program)?);
        }
        std::env::split_paths(&codex_path()?)
            .map(|dir| dir.join(program))
            .find(|file| file.is_file() && rustix::fs::access(file, rustix::fs::Access::EXEC_OK).is_ok())
            .context("Install Codex CLI 0.179 or later on PATH or set AWF_CODEX_PROGRAM to its absolute path")
    }

    #[cfg(windows)]
    pub fn codex_executable(&self) -> Result<PathBuf> {
        let mut program = self.codex_program.clone();
        if program.extension().is_none() {
            program.set_extension("exe");
        }
        anyhow::ensure!(program.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe")), "Specify a native codex.exe");
        if program.is_absolute() && program.is_file() {
            return Ok(program);
        }
        anyhow::ensure!(program.components().count() == 1, "Use an absolute path to codex.exe");
        std::env::split_paths(&codex_path()?)
            .map(|dir| dir.join(&program))
            .find(|file| file.is_file())
            .context("Install codex.exe on PATH or set AWF_CODEX_PROGRAM to the executable")
    }

    pub fn layout(&self) -> Result<Layout> {
        let home = match &self.home {
            Some(home) => home.clone(),
            None => std::env::home_dir().context("find the home folder of this user, or set AWF_RUNTIME_HOME")?.join(".awf808/runtime"),
        };
        private_folder(&home)?;
        #[cfg(not(windows))]
        let home = home.canonicalize().with_context(|| format!("open {}", home.display()))?;
        #[cfg(windows)]
        let home = std::path::absolute(home)?;
        let codex = self.codex_home.clone().unwrap_or_else(|| home.join("codex"));
        let codex = std::path::absolute(codex)?;
        let layout = Layout { home, codex };
        for folder in [layout.attempts(), layout.secrets(), layout.spool(), layout.diagnostics()] {
            private_folder(&folder)?;
        }
        if cfg!(windows) || self.codex_home.is_none() {
            private_folder(&layout.codex)?;
        }
        Ok(layout)
    }

    pub fn attempt_limit(&self) -> Duration {
        Duration::from_secs(self.attempt_minutes.clamp(1, 24 * 60) * 60)
    }
}

/// The trusted Codex process starts in a fresh folder. Ignore empty and
/// relative entries, which would resolve against a different directory.
/// Commands that work on tasks keep the separate, fixed sandbox PATH.
pub fn codex_path() -> Result<std::ffi::OsString> {
    let path = std::env::var_os("PATH").context("Set PATH to the folders containing Codex and its dependencies")?;
    Ok(std::env::join_paths(std::env::split_paths(&path).filter(|dir| dir.is_absolute()))?)
}

impl Layout {
    pub fn registration(&self) -> PathBuf {
        self.home.join("registration.json")
    }
    pub fn machine(&self) -> PathBuf {
        self.home.join("machine")
    }
    pub fn lock(&self) -> PathBuf {
        self.home.join("lock")
    }
    pub fn attempts(&self) -> PathBuf {
        self.home.join("attempts")
    }
    /// One file for each named secret of a connection.
    pub fn secrets(&self) -> PathBuf {
        self.home.join("secrets")
    }
    /// Provider responses that Core has not accepted yet.
    pub fn spool(&self) -> PathBuf {
        self.home.join("spool")
    }
    pub fn diagnostics(&self) -> PathBuf {
        self.home.join("diagnostics")
    }
}

/// Creates a folder that no other user can read.
pub fn private_folder(path: &Path) -> Result<()> {
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(path).with_context(|| format!("create {}", path.display()))?;
    #[cfg(windows)]
    super::service::check_private(path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let metadata = fs::symlink_metadata(path)?;
        anyhow::ensure!(
            metadata.is_dir() && metadata.permissions().mode() & 0o077 == 0,
            "Use a dedicated private directory (mode 0700) for {}",
            path.display()
        );
    }
    Ok(())
}

/// Replaces a private file completely or not at all.
pub fn write_private(path: &Path, content: &[u8]) -> Result<()> {
    let folder = path.parent().context("a private file has a folder")?;
    // Temporary files are created readable by their owner only.
    let mut draft = tempfile::NamedTempFile::new_in(folder).with_context(|| format!("write in {}", folder.display()))?;
    draft.write_all(content)?;
    draft.as_file().sync_all()?;
    draft.persist(path).with_context(|| format!("replace {}", path.display()))?;
    #[cfg(unix)]
    fs::File::open(folder)?.sync_all()?;
    Ok(())
}
