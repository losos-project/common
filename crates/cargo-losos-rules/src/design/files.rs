//! The scripts and style sheets beside the Rust code: a website, a service,
//! the tools of a repository. Their findings are in one record of their own.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use super::rule::Breach;
use super::script::{Dialect, Script};
use super::settings::Settings;
use super::style::Style;
use crate::workspace::Workspace;

/// How a file that is no Rust is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Sheet {
    Script(Dialect),
    Style,
}

impl Sheet {
    /// The name of the record that holds what scripts and styles break.
    pub(crate) fn owner() -> &'static str {
        "scripts"
    }

    /// How `path` is read; none for other files and for tests.
    pub(crate) fn of(path: &Path) -> Option<Sheet> {
        let name = path.file_name()?.to_string_lossy();
        if name.contains(".test.") || name.starts_with("test_") || name.ends_with(".d.ts") {
            return None;
        }
        match path.extension()?.to_str()? {
            "ts" | "tsx" | "js" | "jsx" | "mjs" => Some(Sheet::Script(Dialect::JavaScript)),
            "py" => Some(Sheet::Script(Dialect::Python)),
            "css" => Some(Sheet::Style),
            _ => None,
        }
    }

    pub(crate) fn check(self, text: &str, settings: &Settings) -> Vec<Breach> {
        match self {
            Sheet::Script(dialect) => Script::check(text, dialect, settings),
            Sheet::Style => Style::check(text),
        }
    }

    /// Every script and style sheet of the repository, sorted. Folders of
    /// tests, hidden ones and what a build or an install leaves are skipped.
    pub(crate) fn find(workspace: &Workspace, excluded: &[String]) -> Result<Vec<PathBuf>> {
        let mut folders = vec![workspace.workspace_root().to_path_buf()];
        let mut found = Vec::new();
        while let Some(folder) = folders.pop() {
            let entries = std::fs::read_dir(&folder)
                .with_context(|| format!("cannot list {}", folder.display()))?;
            for entry in entries {
                let entry = entry?;
                let (path, name) = (entry.path(), entry.file_name());
                if Self::is_left_out(&name.to_string_lossy())
                    || workspace.is_excluded(&path, excluded)
                {
                    continue;
                }
                // A link, as a build's `result` is, is not followed.
                let kind = entry.file_type()?;
                if kind.is_dir() {
                    folders.push(path);
                } else if kind.is_file() && Self::of(&path).is_some() {
                    found.push(path);
                }
            }
        }
        found.sort();
        Ok(found)
    }

    fn is_left_out(name: &str) -> bool {
        name.starts_with('.')
            || matches!(
                name,
                "node_modules" | "target" | "dist" | "build" | "test" | "tests"
            )
    }
}
