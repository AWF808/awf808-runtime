//! A Windows task has no directory on the user's computer. Artifact names
//! never become host paths. Only an explicit artifact or checkpoint survives.
use crate::node::config::Layout;
use std::{collections::BTreeMap, path::Path, sync::Mutex};

const FILES: usize = 256;
const BYTES: usize = 64 << 20;

#[derive(Default)]
pub struct Folder(Mutex<BTreeMap<String, Vec<u8>>>);

impl Folder {
    pub fn create(_: &Layout, _: uuid::Uuid) -> anyhow::Result<Self> {
        Ok(Self::default())
    }

    pub fn read(&self, path: &str) -> Result<Vec<u8>, String> {
        self.0.lock().map_err(|_| "Workspace unavailable")?.get(path).cloned().ok_or_else(|| "No such artifact in this attempt".into())
    }

    pub fn write(&self, path: &str, content: &[u8]) -> Result<(), String> {
        if path.len() > 1024
            || path.contains([':', '\\'])
            || path.chars().any(char::is_control)
            || path.split('/').any(|part| matches!(part, "" | "." | ".."))
        {
            return Err("Use a relative artifact name".into());
        }
        let mut files = self.0.lock().map_err(|_| "Workspace unavailable")?;
        let retained = files.iter().filter(|(name, _)| *name != path).map(|(_, bytes)| bytes.len()).sum::<usize>();
        if (files.len() >= FILES && !files.contains_key(path)) || content.len() > BYTES - retained {
            return Err("A Windows attempt may hold up to 256 artifacts and 64 MiB".into());
        }
        files.insert(path.into(), content.to_vec());
        Ok(())
    }
}

pub fn sweep(_: &Path) {
    // Dropping an attempt, including at process exit, releases all its files.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separate_attempts_never_share_attachments() {
        let a = Folder::default();
        let b = Folder::default();
        a.write("result/note.txt", b"first").unwrap();
        assert!(b.read("result/note.txt").is_err());
        b.write("result/note.txt", b"second").unwrap();
        assert_eq!(a.read("result/note.txt").unwrap(), b"first");
        assert_eq!(b.read("result/note.txt").unwrap(), b"second");
    }

    #[test]
    fn rejected_names_and_capacity_preserve_existing_files() {
        let files = Folder::default();
        for name in ["", "/tmp/result", "C:/result", r"files\x", "../result", "file:stream", "a//b"] {
            assert!(files.write(name, b"x").is_err());
        }
        for n in 0..FILES {
            files.write(&n.to_string(), b"x").unwrap();
        }
        assert!(files.write("overflow", b"x").is_err());
        files.write("0", b"replacement").unwrap();
        assert_eq!(files.read("0").unwrap(), b"replacement");
    }
}
