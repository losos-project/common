//! The `files` import: the manifest's file roots, and nothing past them.
//!
//! A path is allowed when it is a root or lies under a directory root, and
//! when no component below the root is a symlink: the host is root, and a
//! link a process with less could plant must not walk it out of the root.

mod atomic;
mod read;
mod write;

use crate::manifest::{Access, FileRoot, Rules};
use crate::wit::Error;
use crate::wit::files::Kind;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

/// A plugin's file roots, and what may be done under them.
#[derive(Debug, Clone, Copy)]
pub struct Files<'a>(pub &'a [FileRoot]);

/// A path the plugin may use, and the root it is under.
pub struct Allowed<'a> {
    pub path: PathBuf,
    pub root: &'a FileRoot,
}

impl<'a> Files<'a> {
    /// Find the root `path` lies in, and check the components below it.
    ///
    /// # Errors
    /// [`Error::Denied`] for a path the roots do not grant.
    pub fn resolve(&self, path: &str, write: bool) -> Result<Allowed<'a>, Error> {
        if !Rules::is_clean_path(path) {
            return Err(Files::denied(format!(
                "{path:?} is not a clean absolute path"
            )));
        }
        // The longest root wins, so a narrower `ro` inside an `rw` holds.
        let root = self
            .0
            .iter()
            .filter(|r| path == r.path || path.starts_with(&format!("{}/", r.path)))
            .max_by_key(|r| r.path.len())
            .ok_or_else(|| Files::denied(format!("{path} is outside the manifest's files")))?;
        if write && root.access != Access::Rw {
            return Err(Files::denied(format!(
                "{} is read-only for this plugin",
                root.path
            )));
        }
        let below = &path[root.path.len()..];
        // Below a root needs the root to be a directory already, so
        // `create-dirs` cannot turn a file root into a directory.
        if !below.is_empty() && !std::fs::metadata(&root.path).is_ok_and(|m| m.is_dir()) {
            return Err(Files::denied(format!("{} is not a directory", root.path)));
        }
        let mut at = PathBuf::from(&root.path);
        for seg in below.split('/').filter(|s| !s.is_empty()) {
            at.push(seg);
            match std::fs::symlink_metadata(&at) {
                Ok(m) if m.file_type().is_symlink() => {
                    return Err(Files::denied(format!("{} is a symlink", at.display())));
                }
                Ok(_) => {}
                // Nothing further down exists either.
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => break,
                Err(e) => return Err(Files::io_error(&e, "checking the path")),
            }
        }
        // A root may be a link the system set up, trusted like the root; a
        // file root is never written through one.
        if path == root.path
            && write
            && std::fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_symlink())
        {
            return Err(Files::denied(format!("{path} is a symlink")));
        }
        Ok(Allowed {
            path: PathBuf::from(path),
            root,
        })
    }

    fn denied(why: impl Into<String>) -> Error {
        Error::Denied(why.into())
    }

    /// An I/O error as the plugin sees it: missing is `not-found`.
    #[must_use]
    pub fn io_error(e: &std::io::Error, what: &str) -> Error {
        match e.kind() {
            std::io::ErrorKind::NotFound => Error::NotFound,
            _ => Error::Failed(format!("{what}: {e}")),
        }
    }

    fn kind_of(ft: std::fs::FileType) -> Kind {
        if ft.is_symlink() {
            Kind::Symlink
        } else if ft.is_dir() {
            Kind::Dir
        } else if ft.is_file() {
            Kind::File
        } else {
            Kind::Other
        }
    }

    /// Open a file without following a final symlink.
    fn open_nofollow(
        path: &Path,
        options: &mut std::fs::OpenOptions,
    ) -> std::io::Result<std::fs::File> {
        let flags = i32::try_from(rustix::fs::OFlags::NOFOLLOW.bits()).unwrap_or(0);
        options.custom_flags(flags).open(path)
    }
}
