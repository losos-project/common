//! The workspace as `cargo metadata` describes it, and the Rust files under
//! its members' folders.

use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};
use serde::Deserialize;

use crate::member::Member;

/// `cargo metadata --no-deps`, the parts read here.
#[derive(Debug, Deserialize)]
pub(crate) struct Workspace {
    workspace_root: PathBuf,
    packages: Vec<Member>,
}

impl Workspace {
    pub(crate) fn workspace_root(&self) -> &Path {
        &self.workspace_root
    }

    pub(crate) fn packages(&self) -> &[Member] {
        &self.packages
    }

    /// The cargo that ran this (`$CARGO`), or the one on PATH.
    pub(crate) fn cargo() -> std::ffi::OsString {
        std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into())
    }

    pub(crate) fn load() -> Result<Workspace> {
        let output = Command::new(Self::cargo())
            .args(["metadata", "--format-version", "1", "--no-deps"])
            .output()
            .context("cannot run `cargo metadata`")?;
        if !output.status.success() {
            bail!(
                "`cargo metadata` failed:\n{}",
                String::from_utf8_lossy(&output.stderr)
            );
        }
        serde_json::from_slice(&output.stdout).context("cannot read `cargo metadata`'s answer")
    }

    /// The member whose folder holds `path` most closely.
    pub(crate) fn member_of(&self, path: &Path) -> Option<&Member> {
        self.packages
            .iter()
            .filter(|member| path.starts_with(member.dir()))
            .max_by_key(|member| member.dir().components().count())
    }

    /// `path` as the baseline names it: relative to the root, with `/`.
    pub(crate) fn relative(&self, path: &Path) -> String {
        let inside = path.strip_prefix(&self.workspace_root).unwrap_or(path);
        inside
            .components()
            .map(|part| part.as_os_str().to_string_lossy())
            .collect::<Vec<_>>()
            .join("/")
    }

    /// Every `.rs` file in a member's folder, sorted, none twice. Build
    /// output, hidden folders and the `excluded` prefixes are skipped.
    pub(crate) fn rust_files(&self, excluded: &[String]) -> Result<Vec<PathBuf>> {
        let mut found = Vec::new();
        for member in &self.packages {
            self.walk(member.dir(), excluded, &mut found)?;
        }
        found.sort();
        found.dedup();
        Ok(found)
    }

    /// Of the files named, the members' Rust files.
    pub(crate) fn pick(&self, named: &[PathBuf], excluded: &[String]) -> Vec<PathBuf> {
        named
            .iter()
            .filter_map(|path| std::fs::canonicalize(path).ok())
            .filter(|path| {
                self.member_of(path).is_some()
                    && path.extension().is_some_and(|ext| ext == "rs")
                    && !self.is_excluded(path, excluded)
                    && !path.components().any(|part| part.as_os_str() == "target")
            })
            .collect()
    }

    /// The text of every `.rs` file of `member`.
    pub(crate) fn sources(&self, member: &Member, excluded: &[String]) -> Result<Vec<String>> {
        let mut found = Vec::new();
        self.walk(member.dir(), excluded, &mut found)?;
        found
            .iter()
            .filter(|path| {
                self.member_of(path)
                    .is_some_and(|owner| owner.manifest_path() == member.manifest_path())
            })
            .map(|path| {
                std::fs::read_to_string(path)
                    .with_context(|| format!("cannot read {}", path.display()))
            })
            .collect()
    }

    fn walk(&self, dir: &Path, excluded: &[String], found: &mut Vec<PathBuf>) -> Result<()> {
        let entries =
            std::fs::read_dir(dir).with_context(|| format!("cannot list {}", dir.display()))?;
        for entry in entries {
            let path = entry?.path();
            let name = path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned());
            let name = name.unwrap_or_default();
            if name.starts_with('.') || name == "target" || self.is_excluded(&path, excluded) {
                continue;
            }
            if path.is_dir() {
                self.walk(&path, excluded, found)?;
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                found.push(path);
            }
        }
        Ok(())
    }

    /// Whether the baseline's `exclude` list names `path` (prefixes).
    pub(crate) fn is_excluded(&self, path: &Path, excluded: &[String]) -> bool {
        let relative = self.relative(path);
        excluded
            .iter()
            .any(|prefix| relative.starts_with(prefix.as_str()))
    }
}
