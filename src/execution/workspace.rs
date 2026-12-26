//! The disposable folders of one attempt.
//!
//! A harness controls everything inside the workspace, including links that
//! point elsewhere. The Runtime runs outside the boundary, so it opens each
//! path one folder at a time and follows no link.

use crate::{
    node::config::{Layout, private_folder},
    sandbox::Place,
};
use anyhow::{Context, Result};
use rustix::{
    fd::OwnedFd,
    fs::{AtFlags, FileType, Mode, OFlags, fstat, mkdirat, open, openat, unlinkat},
    io::Errno,
};
use std::{
    fs::File,
    io::{Read, Write},
    path::{Path, PathBuf},
};

/// Largest single file the Runtime moves in or out of a workspace.
const MOST: u64 = 64 << 20;

pub struct Folder {
    root: PathBuf,
    place: Place,
    /// Holds the control socket. Socket paths must be short, and commands must
    /// not reach it, so it lies outside the attempt.
    control: tempfile::TempDir,
}

impl Folder {
    pub fn create(layout: &Layout, session: uuid::Uuid) -> Result<Folder> {
        let root = layout.attempts().join(session.to_string());
        let place = Place { workspace: root.join("workspace"), temp: root.join("temp") };
        for folder in [&root, &place.workspace, &place.temp] {
            private_folder(folder)?;
        }
        let control = tempfile::Builder::new().prefix("awf-").tempdir().context("create the control folder")?;
        Ok(Folder { root, place, control })
    }

    pub fn place(&self) -> &Place {
        &self.place
    }

    pub fn socket(&self) -> PathBuf {
        self.control.path().join("agent.sock")
    }

    /// Reads one regular file of the workspace.
    pub fn read(&self, path: &str) -> Result<Vec<u8>, String> {
        let (folder, name) = self.walk(path, false)?;
        let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
        let file = openat(&folder, name, flags, Mode::empty()).map_err(|e| describe(path, e))?;
        let about = fstat(&file).map_err(|e| describe(path, e))?;
        if FileType::from_raw_mode(about.st_mode) != FileType::RegularFile {
            return Err(format!("`{path}` is not a regular file"));
        }
        if about.st_nlink > 1 {
            return Err(format!("`{path}` has a second name elsewhere. Copy it to a new file first"));
        }
        let size = u64::try_from(about.st_size).unwrap_or(u64::MAX);
        if size > MOST {
            return Err(format!("`{path}` is larger than {} MiB", MOST >> 20));
        }
        let mut content = Vec::new();
        File::from(file).take(MOST + 1).read_to_end(&mut content).map_err(|e| format!("`{path}`: {e}"))?;
        if content.len() as u64 > MOST { Err(format!("`{path}` grew beyond {} MiB", MOST >> 20)) } else { Ok(content) }
    }

    /// Writes one file and replaces what had its name.
    pub fn write(&self, path: &str, content: &[u8]) -> Result<(), String> {
        let (folder, name) = self.walk(path, true)?;
        match unlinkat(&folder, name, AtFlags::empty()) {
            Ok(()) | Err(Errno::NOENT) => {}
            Err(e) => return Err(describe(path, e)),
        }
        let flags = OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC;
        let file = openat(&folder, name, flags, Mode::from_raw_mode(0o600)).map_err(|e| describe(path, e))?;
        File::from(file).write_all(content).map_err(|e| format!("`{path}`: {e}"))
    }

    /// Opens the folder that holds `path`, creating missing ones on request.
    fn walk<'a>(&self, path: &'a str, create: bool) -> Result<(OwnedFd, &'a str), String> {
        let bad = path.is_empty() || path.contains('\0') || path.split('/').any(|part| part.is_empty() || part == "." || part == "..");
        if bad {
            return Err(format!("`{path}` must be a plain path inside the workspace, such as `notes/result.md`"));
        }
        let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
        let mut folder = open(&self.place.workspace, flags, Mode::empty()).map_err(|e| describe(path, e))?;
        let (parents, name) = path.rsplit_once('/').unwrap_or(("", path));
        for part in parents.split('/').filter(|p| !p.is_empty()) {
            if create {
                match mkdirat(&folder, part, Mode::from_raw_mode(0o700)) {
                    Ok(()) | Err(Errno::EXIST) => {}
                    Err(e) => return Err(describe(path, e)),
                }
            }
            folder = openat(&folder, part, flags, Mode::empty()).map_err(|e| describe(path, e))?;
        }
        Ok((folder, name))
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        if let Err(e) = std::fs::remove_dir_all(&self.root) {
            tracing::warn!(path = %self.root.display(), error = %e, "scratch space was not removed");
        }
    }
}

fn describe(path: &str, error: Errno) -> String {
    match error {
        Errno::NOENT => format!("`{path}` does not exist in the workspace"),
        Errno::LOOP | Errno::MLINK | Errno::NOTDIR => format!("`{path}` passes through a link or a file. Use a plain path"),
        other => format!("`{path}`: {other}"),
    }
}

/// Removes what earlier processes left. Only the holder of the lock may call this.
pub fn sweep(attempts: &Path) {
    for entry in std::fs::read_dir(attempts).into_iter().flatten().flatten() {
        if entry.file_name().to_str().is_none_or(|name| uuid::Uuid::parse_str(name).is_err()) {
            continue;
        }
        if let Err(e) = std::fs::remove_dir_all(entry.path()) {
            tracing::warn!(path = %entry.path().display(), error = %e, "old scratch space was not removed");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    #[test]
    fn no_link_leads_the_runtime_out_of_a_workspace() {
        let home = tempfile::tempdir().unwrap();
        let layout = Layout { home: home.path().canonicalize().unwrap(), codex: PathBuf::new() };
        private_folder(&layout.attempts()).unwrap();
        let folder = Folder::create(&layout, uuid::Uuid::new_v4()).unwrap();
        let secret = layout.home.join("secret");
        std::fs::write(&secret, "secret").unwrap();
        let workspace = folder.place().workspace.clone();
        symlink(&secret, workspace.join("file")).unwrap();
        symlink(&layout.home, workspace.join("folder")).unwrap();
        std::fs::hard_link(&secret, workspace.join("twin")).unwrap();
        for path in ["file", "folder/secret", "twin", "../secret", "/etc/hosts", "a//b", "", "."] {
            assert!(folder.read(path).is_err(), "{path} was read");
        }
        assert!(folder.write("folder/planted", b"x").is_err());
        assert!(!layout.home.join("planted").exists());
        // Writing over a link replaces the link and leaves its target alone.
        folder.write("file", b"mine").unwrap();
        assert_eq!((folder.read("file").unwrap(), std::fs::read(&secret).unwrap()), (b"mine".to_vec(), b"secret".to_vec()));
        folder.write("new/deep/file", b"x").unwrap();
        assert_eq!(folder.read("new/deep/file").unwrap(), b"x");
        let root = folder.root.clone();
        drop(folder);
        assert!(!root.exists() && secret.exists());
    }
}
