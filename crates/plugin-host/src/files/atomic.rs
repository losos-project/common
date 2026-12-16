//! Replacing a file atomically: a fresh temporary beside it, fsync, rename.

use std::io::Write;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

/// How the new file is made.
pub(super) struct Atomic {
    /// Its permission bits, from the moment it exists.
    pub(super) mode: u32,
    /// Handed to this uid and its group through the open descriptor.
    pub(super) owner: Option<u32>,
}

impl Atomic {
    /// Write `content` to `path`. Its directory is resolved first and made
    /// (0o755) when missing; the final name is never followed.
    pub(super) fn write(&self, path: &Path, content: &[u8]) -> Result<(), String> {
        let dir = path
            .parent()
            .filter(|d| !d.as_os_str().is_empty())
            .ok_or_else(|| "path must name a file in a directory".to_string())?;
        let name = path
            .file_name()
            .ok_or_else(|| "path has no file name".to_string())?;
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o755)
            .create(dir)
            .map_err(|e| format!("creating {}: {e}", dir.display()))?;
        let dir = std::fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
        let path = dir.join(name);
        let tmp = Atomic::temp_path(&path);
        if let Err(e) = self.fill(&tmp, content) {
            let _ = std::fs::remove_file(&tmp);
            return Err(format!("writing {}: {e}", tmp.display()));
        }
        if let Err(e) = std::fs::rename(&tmp, &path) {
            let _ = std::fs::remove_file(&tmp);
            return Err(format!(
                "renaming {} to {}: {e}",
                tmp.display(),
                path.display()
            ));
        }
        // The rename is durable once the directory entry is on disk too; a
        // failure here leaves the new content live, worth a journal line.
        if let Err(e) = std::fs::File::open(&dir).and_then(|d| d.sync_all()) {
            tracing::warn!(dir = %dir.display(), error = %e, "could not sync the directory");
        }
        Ok(())
    }

    /// `.name.<pid>.<random>.tmp` beside `path`.
    fn temp_path(path: &Path) -> PathBuf {
        let mut noise = [0u8; 8];
        let _ = rustix::rand::getrandom(&mut noise, rustix::rand::GetRandomFlags::empty());
        let name = path.file_name().map_or_else(
            || "plugin".to_string(),
            |n| n.to_string_lossy().into_owned(),
        );
        path.with_file_name(format!(
            ".{name}.{}.{:016x}.tmp",
            std::process::id(),
            u64::from_le_bytes(noise)
        ))
    }

    /// A fresh file with the mode it keeps; the owner set on the descriptor
    /// (a path-based chown after the rename would follow a link).
    fn fill(&self, tmp: &Path, content: &[u8]) -> std::io::Result<()> {
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(self.mode)
            .open(tmp)?;
        if let Some(uid) = self.owner {
            std::os::unix::fs::fchown(&file, Some(uid), Some(uid))?;
        }
        file.write_all(content)?;
        // Without this the rename can land before the bytes do.
        file.sync_all()
    }
}
