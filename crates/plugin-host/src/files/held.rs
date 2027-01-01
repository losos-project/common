//! Holding the directory a path is in, so that nothing moves it meanwhile.
//!
//! A path checked and then opened by name could lead through a link put there
//! in between. So each directory below the root is opened in turn, never
//! through a link, and the work is done inside the last one.

use super::{Allowed, Files};
use crate::wit::Error;
use rustix::fs::{Mode, OFlags};
use std::fs::DirBuilder;
use std::os::fd::{AsRawFd, OwnedFd};
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};

/// An open directory, and the name in it that is asked for.
pub(super) struct Held {
    folder: OwnedFd,
    name: String,
}

impl Held {
    /// The name asked for, in the held directory wherever that is now.
    pub(super) fn path(&self) -> PathBuf {
        self.folder().join(&self.name)
    }

    /// The held directory itself.
    pub(super) fn folder(&self) -> PathBuf {
        Self::of(&self.folder)
    }

    pub(super) fn name(&self) -> &str {
        &self.name
    }

    /// The kernel's own name for an open file, which no rename changes.
    fn of(open: &OwnedFd) -> PathBuf {
        PathBuf::from(format!("/proc/self/fd/{}", open.as_raw_fd()))
    }

    fn flags() -> OFlags {
        OFlags::PATH | OFlags::DIRECTORY | OFlags::CLOEXEC
    }

    /// Opens a directory of the system's own, links and all.
    fn trusted(path: &Path) -> std::io::Result<OwnedFd> {
        Ok(rustix::fs::open(path, Self::flags(), Mode::empty())?)
    }

    /// Opens `name` in `folder`, made with `make`'s permission bits when it
    /// is missing and `make` is given. A link is not a directory here.
    fn step(folder: &OwnedFd, name: &str, make: Option<u32>) -> std::io::Result<OwnedFd> {
        let open = || {
            rustix::fs::openat(
                folder,
                name,
                Self::flags() | OFlags::NOFOLLOW,
                Mode::empty(),
            )
        };
        match (open(), make) {
            (Err(rustix::io::Errno::NOENT), Some(mode)) => {
                match rustix::fs::mkdirat(folder, name, Mode::from_raw_mode(mode)) {
                    Ok(()) | Err(rustix::io::Errno::EXIST) => Ok(open()?),
                    Err(error) => Err(error.into()),
                }
            }
            (opened, _) => Ok(opened?),
        }
    }
}

impl Allowed<'_> {
    /// Holds the directory `path` is in. With `make`, missing directories
    /// are made with those permission bits.
    pub(super) fn hold(&self, make: Option<u32>) -> Result<Held, Error> {
        let text = self.path.to_string_lossy();
        let (Some(parent), Some(name)) = (self.path.parent(), self.path.file_name()) else {
            return Err(Files::denied(format!("{text} has no directory")));
        };
        let failed = |error: std::io::Error| Files::io_error(&error, &text);
        let root = Path::new(&self.root.path);
        // What a root is in belongs to the system, like the root.
        let folder = if let Ok(below) = parent.strip_prefix(root) {
            self.walk(Held::trusted(root).map_err(failed)?, below, make)?
        } else {
            if let Some(mode) = make {
                DirBuilder::new()
                    .recursive(true)
                    .mode(mode)
                    .create(parent)
                    .map_err(failed)?;
            }
            Held::trusted(parent).map_err(failed)?
        };
        Ok(Held {
            folder,
            name: name.to_string_lossy().into_owned(),
        })
    }

    /// Opens `path` itself as a directory and gives a name for it that holds
    /// for as long as the handle beside it is kept.
    pub(super) fn enter(&self) -> Result<(OwnedFd, PathBuf), Error> {
        let root = Path::new(&self.root.path);
        let below = self.path.strip_prefix(root).unwrap_or(Path::new(""));
        let text = self.path.to_string_lossy();
        let start = Held::trusted(root).map_err(|error| Files::io_error(&error, &text))?;
        let open = self.walk(start, below, None)?;
        let name = Held::of(&open);
        Ok((open, name))
    }

    /// From `start` down through each directory of `below`.
    fn walk(&self, start: OwnedFd, below: &Path, make: Option<u32>) -> Result<OwnedFd, Error> {
        below.iter().try_fold(start, |folder, segment| {
            Held::step(&folder, &segment.to_string_lossy(), make).map_err(|error| {
                if error.kind() == std::io::ErrorKind::NotADirectory {
                    return Files::denied(format!(
                        "{} leads through something that is not a directory",
                        self.path.display()
                    ));
                }
                Files::io_error(&error, &self.path.to_string_lossy())
            })
        })
    }
}
