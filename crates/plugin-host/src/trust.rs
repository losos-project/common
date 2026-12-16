//! Where the host will load a plugin from.
//!
//! A plugin runs inside the host, which is root, and its manifest is its
//! whole grant. So the only plugins loaded are ones nobody on the machine
//! can change: files under one trusted root (the Nix store on `LosOS`, a
//! verity `/usr` elsewhere), on a read-only mount, owned by root and with
//! no write bit for anyone. Each file is checked where its links lead.

use crate::error::{LoadError, LoadResult};
use crate::manifest::Rules;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

/// What a plugin's files must satisfy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trust {
    /// Every file, links resolved, must be under this directory.
    pub root: PathBuf,
    /// And on a filesystem mounted read-only.
    pub read_only_mount: bool,
    /// And owned by root.
    pub root_owned: bool,
}

/// One plugin found in the directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    pub name: String,
    pub wasm: PathBuf,
    pub manifest: PathBuf,
}

impl Trust {
    /// The rule a host runs under: `root`, read-only, root's. Which root is
    /// the system's choice: `/nix/store` on `LosOS`, the image's `/usr`.
    #[must_use]
    pub fn sealed(root: impl Into<PathBuf>) -> Self {
        Trust {
            root: root.into(),
            read_only_mount: true,
            root_owned: true,
        }
    }

    /// `root` without the mount and owner checks, which a test cannot meet.
    /// The write-bit checks still hold. Never for a shipped build.
    #[must_use]
    pub fn unchecked_mount(root: impl Into<PathBuf>) -> Self {
        Trust {
            root: root.into(),
            read_only_mount: false,
            root_owned: false,
        }
    }

    fn io(e: &std::io::Error, what: &str, path: &Path) -> LoadError {
        LoadError::new(format!("{what} {}: {e}", path.display()))
    }

    /// Check one path: resolved, inside the root, read-only, nobody's to
    /// write, and every directory from it up to the root the same.
    fn check(&self, path: &Path, want_dir: bool) -> LoadResult<PathBuf> {
        let real = std::fs::canonicalize(path).map_err(|e| Trust::io(&e, "resolving", path))?;
        let root = std::fs::canonicalize(&self.root)
            .map_err(|e| Trust::io(&e, "resolving", &self.root))?;
        if !real.starts_with(&root) || real == root {
            return Err(LoadError::new(format!(
                "{} is outside {}; plugins load only from there",
                real.display(),
                root.display()
            )));
        }
        let mut at = real.as_path();
        loop {
            let meta = std::fs::metadata(at).map_err(|e| Trust::io(&e, "reading", at))?;
            if at == real {
                if want_dir && !meta.is_dir() {
                    return Err(LoadError::new(format!(
                        "{} is not a directory",
                        at.display()
                    )));
                }
                if !want_dir && !meta.is_file() {
                    return Err(LoadError::new(format!(
                        "{} is not a regular file",
                        at.display()
                    )));
                }
            }
            if at != root.as_path() {
                self.sealed_entry(at, &meta)?;
            }
            match at.parent() {
                Some(parent) if at != root.as_path() => at = parent,
                _ => break,
            }
        }
        if self.read_only_mount {
            let vfs = rustix::fs::statvfs(&real)
                .map_err(|e| LoadError::new(format!("statvfs {}: {e}", real.display())))?;
            if !vfs.f_flag.contains(rustix::fs::StatVfsMountFlags::RDONLY) {
                return Err(LoadError::new(format!(
                    "{} is on a filesystem mounted read-write; plugins load only from a read-only one",
                    real.display()
                )));
            }
        }
        Ok(real)
    }

    fn sealed_entry(&self, at: &Path, meta: &std::fs::Metadata) -> LoadResult<()> {
        if meta.mode() & 0o222 != 0 {
            return Err(LoadError::new(format!(
                "{} is writable (mode {:o}); plugins load only from read-only files",
                at.display(),
                meta.mode() & 0o7777
            )));
        }
        if self.root_owned && meta.uid() != 0 {
            return Err(LoadError::new(format!("{} is not root's", at.display())));
        }
        Ok(())
    }

    /// Every plugin in `dir`: each `<name>.wasm` with its `<name>.json`,
    /// both checked, sorted by name.
    ///
    /// # Errors
    /// The first file that fails a check, or a plugin without its manifest.
    pub fn discover(&self, dir: &Path) -> LoadResult<Vec<Found>> {
        let dir = self.check(dir, true)?;
        let mut found = Vec::new();
        let entries = std::fs::read_dir(&dir).map_err(|e| Trust::io(&e, "listing", &dir))?;
        for entry in entries {
            let entry = entry.map_err(|e| Trust::io(&e, "listing", &dir))?;
            let name = entry.file_name().to_string_lossy().into_owned();
            let Some(stem) = name.strip_suffix(".wasm") else {
                continue;
            };
            if !Rules::is_name(stem) {
                return Err(LoadError::new(format!("{name}: not a plugin name")));
            }
            let wasm = self.check(&entry.path(), false)?;
            let manifest_path = dir.join(format!("{stem}.json"));
            if !manifest_path.exists() {
                return Err(LoadError::new(format!(
                    "{name} has no {stem}.json beside it"
                )));
            }
            let manifest = self.check(&manifest_path, false)?;
            found.push(Found {
                name: stem.to_string(),
                wasm,
                manifest,
            });
        }
        found.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(found)
    }
}
