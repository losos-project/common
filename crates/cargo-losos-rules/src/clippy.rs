//! `cargo losos-rules --clippy`: Clippy with this tool's lints denied. They
//! follow the lints a manifest sets, so none of those can loosen them.

use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail};

/// The lints denied in every crate.
pub(crate) struct ClippyRules;

impl ClippyRules {
    pub(crate) fn denied() -> [&'static str; 5] {
        [
            "warnings",
            "clippy::all",
            "clippy::pedantic",
            "clippy::perf",
            "clippy::too_many_lines",
        ]
    }

    /// The one setting a repository's clippy.toml may hold: the names it
    /// writes in doc comments. Any other could loosen a lint.
    pub(crate) fn foreign_setting(text: &str) -> Option<&str> {
        text.lines()
            .filter(|line| !line.trim_start().starts_with('#'))
            .filter_map(|line| line.split_once('='))
            .map(|(key, _)| key.trim().trim_matches(['"', '\'']))
            .find(|key| *key != "doc-valid-idents")
    }
}

/// One run of `cargo clippy`.
pub(crate) struct ClippyRun<'args> {
    arguments: &'args [String],
}

impl<'args> ClippyRun<'args> {
    /// `arguments` go to `cargo clippy`: which crates, which target, `--fix`.
    pub(crate) fn new(arguments: &'args [String]) -> Result<ClippyRun<'args>> {
        if arguments.iter().any(|argument| argument == "--") {
            bail!("cargo losos-rules sets what follows `--` itself; pass only cargo's arguments");
        }
        Ok(ClippyRun { arguments })
    }

    /// The arguments of `cargo-clippy`, its own name first.
    pub(crate) fn command_line(&self) -> Vec<String> {
        let mut line = vec!["clippy".to_owned()];
        line.extend_from_slice(self.arguments);
        line.push("--".to_owned());
        for lint in ClippyRules::denied() {
            line.extend(["-D".to_owned(), lint.to_owned()]);
        }
        line
    }

    /// Runs it with the configuration at the workspace's `root`, so that a
    /// clippy.toml deeper in the tree is not read. `cargo clippy` would take
    /// the one in `~/.cargo/bin` before the one on PATH, whose Rust this is.
    pub(crate) fn run(&self, root: &Path) -> Result<()> {
        for name in ["clippy.toml", ".clippy.toml"] {
            let path = root.join(name);
            if !path.exists() {
                continue;
            }
            let text = std::fs::read_to_string(&path)
                .with_context(|| format!("cannot read {}", path.display()))?;
            if let Some(key) = ClippyRules::foreign_setting(&text) {
                bail!(
                    "{} sets `{key}`; only doc-valid-idents may be set there",
                    path.display()
                );
            }
        }
        let status = Command::new("cargo-clippy")
            .args(self.command_line())
            .env("CLIPPY_CONF_DIR", root)
            .status()
            .context("cannot run `cargo-clippy`")?;
        if !status.success() {
            bail!("clippy found problems; see above");
        }
        Ok(())
    }
}
