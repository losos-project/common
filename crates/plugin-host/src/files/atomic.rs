//! Replacing a file atomically: a fresh temporary beside it, fsync, rename.

use super::held::Held;
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

/// How the new file is made.
pub(super) struct Atomic {
    /// Its permission bits, from the moment it exists.
    pub(super) mode: u32,
    /// Handed to this uid and its group through the open descriptor.
    pub(super) owner: Option<u32>,
}

impl Atomic {
    /// Write `content` to the name `held` is for, which is never followed.
    pub(super) fn write(&self, held: &Held, content: &[u8]) -> Result<(), String> {
        let (path, folder) = (held.path(), held.folder());
        let tmp = folder.join(Atomic::temp_name(held.name()));
        if let Err(e) = self.fill(&tmp, content) {
            let _ = std::fs::remove_file(&tmp);
            return Err(format!("writing the new file: {e}"));
        }
        if let Err(e) = std::fs::rename(&tmp, &path) {
            let _ = std::fs::remove_file(&tmp);
            return Err(format!("putting the new file in place: {e}"));
        }
        // The rename is durable once the directory entry is on disk too; a
        // failure here leaves the new content live, worth a journal line.
        if let Err(e) = std::fs::File::open(&folder).and_then(|d| d.sync_all()) {
            tracing::warn!(file = held.name(), error = %e, "could not sync the directory");
        }
        Ok(())
    }

    /// `.name.<pid>.<random>.tmp`, for a file beside the real one.
    fn temp_name(name: &str) -> String {
        let mut noise = [0u8; 8];
        let _ = rustix::rand::getrandom(&mut noise, rustix::rand::GetRandomFlags::empty());
        format!(
            ".{name}.{}.{:016x}.tmp",
            std::process::id(),
            u64::from_le_bytes(noise)
        )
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
