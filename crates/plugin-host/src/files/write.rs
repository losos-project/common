//! Writing under the roots.

use super::Files;
use super::atomic::Atomic;
use crate::wit::Error;
use crate::wit::files::WriteOptions;
use std::io::{ErrorKind, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};

impl Files<'_> {
    /// Replace the file atomically, handing it to `owner` where the root
    /// grants `chown`.
    ///
    /// # Errors
    /// Denied, or the write failed.
    pub fn write(&self, path: &str, data: &[u8], options: &WriteOptions) -> Result<(), Error> {
        let a = self.resolve(path, true)?;
        if let Some(uid) = options.owner
            && !a.root.chown.contains(&uid)
        {
            return Err(Files::denied(format!(
                "{} may not hand files to uid {uid}",
                a.root.path
            )));
        }
        let mode = options.mode.unwrap_or(0o644) & 0o777;
        // Missing directories are made whatever `create-dirs` says, as they
        // always were; a plugin may count on it.
        let held = a.hold(Some(0o755))?;
        Atomic {
            mode,
            owner: options.owner,
        }
        .write(&held, data)
        .map_err(|why| Error::Failed(format!("{path}: {why}")))
    }

    /// Add to the end of the file, creating it 0o600.
    ///
    /// # Errors
    /// Denied, or the write failed.
    pub fn append(&self, path: &str, data: &[u8]) -> Result<(), Error> {
        let a = self.resolve(path, true)?;
        let mut options = std::fs::OpenOptions::new();
        options.append(true).create(true).mode(0o600);
        let mut f = Files::open_regular(&a.hold(None)?, &mut options, path)?;
        f.write_all(data).map_err(|e| Files::io_error(&e, path))
    }

    /// A file or an empty directory; a root stays.
    ///
    /// # Errors
    /// Denied, or not found.
    pub fn remove(&self, path: &str) -> Result<(), Error> {
        let a = self.resolve(path, true)?;
        let held = a.hold(None)?;
        let meta = std::fs::symlink_metadata(held.path()).map_err(|e| Files::io_error(&e, path))?;
        if meta.is_dir() {
            if path == a.root.path {
                return Err(Files::denied(format!("{path} is a root; it stays")));
            }
            std::fs::remove_dir(held.path()).map_err(|e| Files::io_error(&e, path))
        } else {
            std::fs::remove_file(held.path()).map_err(|e| Files::io_error(&e, path))
        }
    }

    /// A directory and everything in it; a root stays.
    ///
    /// # Errors
    /// Denied, or not found.
    pub fn remove_tree(&self, path: &str) -> Result<(), Error> {
        let a = self.resolve(path, true)?;
        if path == a.root.path {
            return Err(Files::denied(format!("{path} is a root; it stays")));
        }
        let held = a.hold(None)?;
        let meta = std::fs::symlink_metadata(held.path()).map_err(|e| Files::io_error(&e, path))?;
        if meta.is_dir() {
            // remove_dir_all does not follow symlinks inside the tree.
            std::fs::remove_dir_all(held.path()).map_err(|e| Files::io_error(&e, path))
        } else {
            std::fs::remove_file(held.path()).map_err(|e| Files::io_error(&e, path))
        }
    }

    /// Move `src` to `dst`, both writable; a root stays where it is.
    ///
    /// # Errors
    /// Denied, or not found.
    pub fn rename(&self, src: &str, dst: &str) -> Result<(), Error> {
        let from = self.resolve(src, true)?;
        let to = self.resolve(dst, true)?;
        if src == from.root.path {
            return Err(Files::denied(format!("{src} is a root; it stays")));
        }
        std::fs::rename(from.hold(None)?.path(), to.hold(None)?.path())
            .map_err(|e| Files::io_error(&e, src))
    }

    /// A directory with its parents; fine when it is there.
    ///
    /// # Errors
    /// Denied, or the creation failed.
    pub fn create_dir(&self, path: &str, mode: Option<u32>) -> Result<(), Error> {
        let a = self.resolve(path, true)?;
        let mode = mode.unwrap_or(0o755) & 0o777;
        let held = a.hold(Some(mode))?;
        match std::fs::DirBuilder::new().mode(mode).create(held.path()) {
            Err(e) if e.kind() == ErrorKind::AlreadyExists && held.path().is_dir() => Ok(()),
            result => result.map_err(|e| Files::io_error(&e, path)),
        }
    }
}
