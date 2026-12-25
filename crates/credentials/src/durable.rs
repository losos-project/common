//! Putting a sealed file in place so that a power cut cannot lose it.

use std::fs::{File, Permissions};
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

/// A sealed file, written beside its place and not yet in it.
pub(crate) struct Draft<'a>(pub(crate) &'a Path);

impl Draft<'_> {
    /// Move the draft over `out`, root's alone. Once this returns `Ok` the
    /// file is on the disk: its bytes before the rename, which could
    /// otherwise land first and leave an empty file, and the rename itself.
    pub(crate) fn keep(&self, out: &Path) -> io::Result<()> {
        let file = File::open(self.0)?;
        file.set_permissions(Permissions::from_mode(0o600))?;
        file.sync_all()?;
        std::fs::rename(self.0, out)?;
        let dir = out
            .parent()
            .filter(|dir| !dir.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        File::open(dir)?.sync_all()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_draft_replaces_the_file_and_is_roots_alone() {
        let dir = tempfile::tempdir().unwrap();
        let (new, out) = (dir.path().join("key.new"), dir.path().join("key"));
        std::fs::write(&out, b"old").unwrap();
        std::fs::write(&new, b"sealed").unwrap();
        std::fs::set_permissions(&new, Permissions::from_mode(0o644)).unwrap();
        Draft(&new).keep(&out).unwrap();
        assert_eq!(std::fs::read(&out).unwrap(), b"sealed");
        let mode = std::fs::metadata(&out).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
        assert!(!new.exists());
    }

    #[test]
    fn a_missing_draft_leaves_the_file_as_it_was() {
        let dir = tempfile::tempdir().unwrap();
        let out = dir.path().join("key");
        std::fs::write(&out, b"old").unwrap();
        assert!(Draft(&dir.path().join("key.new")).keep(&out).is_err());
        assert_eq!(std::fs::read(&out).unwrap(), b"old");
    }
}
