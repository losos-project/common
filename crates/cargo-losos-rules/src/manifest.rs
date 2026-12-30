//! Rule 6: every member takes the workspace's lints and sets none of its
//! own, and the workspace leaves Clippy's to `--clippy`. Read from the
//! manifest's text, a table header per line.

use crate::rule::{Finding, Rule};

/// Checks one member's Cargo.toml.
pub(crate) struct ManifestCheck;

impl ManifestCheck {
    fn header(line: &str) -> Option<&str> {
        let line = line.trim();
        line.strip_prefix('[')?.strip_suffix(']').map(str::trim)
    }

    fn is_workspace_true(line: &str) -> bool {
        let compact: String = line
            .split('#')
            .next()
            .unwrap_or("")
            .split_whitespace()
            .collect();
        compact == "workspace=true"
    }

    /// Checks the workspace's own manifest: a table of Clippy lints there
    /// would be a second copy of the ones in `clippy.rs`.
    pub(crate) fn check_root(text: &str) -> Vec<Finding> {
        text.lines()
            .filter_map(Self::header)
            .filter(|header| header.starts_with("workspace.lints.clippy"))
            .map(|header| {
                Finding::new(
                    Rule::LocalLints,
                    format!("own table [{header}]; `cargo losos-rules --clippy` holds these"),
                )
            })
            .collect()
    }

    /// `forbids` is false for a crate that may hold unsafe code: the
    /// workspace's lints forbid that, so it cannot take them.
    pub(crate) fn check(text: &str, forbids: bool) -> Vec<Finding> {
        let mut findings = Vec::new();
        let mut in_lints = false;
        let mut inherits = false;
        for line in text.lines() {
            if let Some(header) = Self::header(line) {
                in_lints = header == "lints";
                if header.starts_with("lints.") {
                    findings.push(Finding::new(
                        Rule::LocalLints,
                        format!("own table [{header}]"),
                    ));
                }
            } else if in_lints && Self::is_workspace_true(line) {
                inherits = true;
            } else if in_lints && !line.trim().is_empty() && !line.trim_start().starts_with('#') {
                findings.push(Finding::new(
                    Rule::LocalLints,
                    format!("[lints] sets `{}`", line.trim()),
                ));
            }
        }
        if forbids && !inherits {
            findings.push(Finding::new(
                Rule::LocalLints,
                "no `[lints] workspace = true`",
            ));
        }
        findings
    }
}
