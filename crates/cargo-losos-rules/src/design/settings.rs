//! nix/design-rules.json: what only the repository can say. The names its
//! code must ask the system for, and the crates it has given up.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use super::rule::DesignRule;

/// The file as it is kept.
#[derive(Debug, Default, Deserialize, Serialize)]
pub(crate) struct Settings {
    /// Folders and files left out, by how their path starts.
    #[serde(default)]
    exclude: Vec<String>,
    /// A name no string may hold, and what to ask instead.
    #[serde(default)]
    names: BTreeMap<String, String>,
    /// A crate nothing may depend on, and what to use instead.
    #[serde(default)]
    crates: BTreeMap<String, String>,
    /// A rule that only informs for now, and what it waits for.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    waiting: BTreeMap<String, String>,
}

impl Settings {
    pub(crate) fn path(root: &Path) -> PathBuf {
        root.join("nix").join("design-rules.json")
    }

    /// Reads the file; a repository without one names nothing.
    pub(crate) fn load(root: &Path) -> Result<Settings> {
        let path = Self::path(root);
        if !path.exists() {
            return Ok(Settings::default());
        }
        let text = std::fs::read_to_string(&path)
            .with_context(|| format!("cannot read {}", path.display()))?;
        serde_json::from_str(&text).with_context(|| format!("{} is not valid", path.display()))
    }

    pub(crate) fn exclude(&self) -> &[String] {
        &self.exclude
    }

    pub(crate) fn crates(&self) -> &BTreeMap<String, String> {
        &self.crates
    }

    /// What `rule` waits for, if it does.
    pub(crate) fn waits_for(&self, rule: DesignRule) -> Option<&str> {
        self.waiting.get(rule.name()).map(String::as_str)
    }

    /// The names of the rules that wait.
    pub(crate) fn waiting(&self) -> impl Iterator<Item = &str> {
        self.waiting.keys().map(String::as_str)
    }

    /// The first name `text` holds as a word of its own, and what to ask
    /// instead. Case does not count.
    pub(crate) fn named_in(&self, text: &str) -> Option<(&str, &str)> {
        let text = text.to_lowercase();
        self.names
            .iter()
            .find(|(name, _)| Self::holds_word(&text, &name.to_lowercase()))
            .map(|(name, instead)| (name.as_str(), instead.as_str()))
    }

    fn holds_word(text: &str, word: &str) -> bool {
        text.match_indices(word).any(|(start, found)| {
            let before = text[..start].chars().next_back();
            let after = text[start + found.len()..].chars().next();
            !before.is_some_and(char::is_alphanumeric) && !after.is_some_and(char::is_alphanumeric)
        })
    }
}
