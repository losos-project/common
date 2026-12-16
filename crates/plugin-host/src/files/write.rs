//! Writing under the roots.

use super::Files;
use super::atomic::Atomic;
use crate::wit::Error;
use crate::wit::files::WriteOptions;
use std::io::Write;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::Path;

impl Files<'_> {
    /// Create `dir` and its missing parents, all inside a root.
    fn create_parents(&self, dir: &Path, mode: u32) -> Result<(), Error> {
        if dir.exists() {
            return Ok(());
        }
        let dir_str = dir.to_string_lossy();
        // Every level that gets created must itself be allowed.
        self.resolve(&dir_str, true)?;
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(mode)
            .create(dir)
            .map_err(|e| Files::io_error(&e, &dir_str))
    }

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
        let parent = a
            .path
            .parent()
            .ok_or_else(|| Files::denied("a file needs a directory"))?;
        if options.create_dirs {
            self.create_parents(parent, 0o755)?;
        }
        Atomic {
            mode,
            owner: options.owner,
        }
        .write(&a.path, data)
        .map_err(Error::Failed)
    }

    /// Add to the end of the file, creating it 0o600.
    ///
    /// # Errors
    /// Denied, or the write failed.
    pub fn append(&self, path: &str, data: &[u8]) -> Result<(), Error> {
        let a = self.resolve(path, true)?;
        let mut options = std::fs::OpenOptions::new();
        options.append(true).create(true).mode(0o600);
        let mut f =
            Files::open_nofollow(&a.path, &mut options).map_err(|e| Files::io_error(&e, path))?;
        f.write_all(data).map_err(|e| Files::io_error(&e, path))
    }

    /// A file or an empty directory; a root stays.
    ///
    /// # Errors
    /// Denied, or not found.
    pub fn remove(&self, path: &str) -> Result<(), Error> {
        let a = self.resolve(path, true)?;
        let meta = std::fs::symlink_metadata(&a.path).map_err(|e| Files::io_error(&e, path))?;
        if meta.is_dir() {
            if path == a.root.path {
                return Err(Files::denied(format!("{path} is a root; it stays")));
            }
            std::fs::remove_dir(&a.path).map_err(|e| Files::io_error(&e, path))
        } else {
            std::fs::remove_file(&a.path).map_err(|e| Files::io_error(&e, path))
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
        let meta = std::fs::symlink_metadata(&a.path).map_err(|e| Files::io_error(&e, path))?;
        if meta.is_dir() {
            // remove_dir_all does not follow symlinks inside the tree.
            std::fs::remove_dir_all(&a.path).map_err(|e| Files::io_error(&e, path))
        } else {
            std::fs::remove_file(&a.path).map_err(|e| Files::io_error(&e, path))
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
        std::fs::rename(&from.path, &to.path).map_err(|e| Files::io_error(&e, src))
    }

    /// A directory with its parents; fine when it is there.
    ///
    /// # Errors
    /// Denied, or the creation failed.
    pub fn create_dir(&self, path: &str, mode: Option<u32>) -> Result<(), Error> {
        let a = self.resolve(path, true)?;
        self.create_parents(&a.path, mode.unwrap_or(0o755) & 0o777)
    }
}
