//! nix/design-rules/<crate>.json: what of a crate may break a rule. `old` is
//! what was there when the rule came and may only fall; `allowed` is what the
//! rule does not mean, with the reason. One file per crate, so two changes to
//! different crates never edit the same one.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use super::rule::DesignRule;
use crate::baseline::Counts;

/// What is allowed to stay, and why.
#[derive(Debug, Deserialize, Serialize)]
pub(crate) struct Allowance {
    why: String,
    /// How many; without it, any number, for the place that defines them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    most: Option<usize>,
}

/// One crate's record.
#[derive(Debug, Default, Deserialize, Serialize)]
pub(crate) struct Record {
    /// Per file or folder (ending in `/`), and rule.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    allowed: BTreeMap<String, BTreeMap<String, Allowance>>,
    /// Per file and rule.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    old: BTreeMap<String, Counts>,
}

/// How a file's findings of one rule compare with the record.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Standing {
    /// More than the `may` that are recorded.
    Over {
        may: usize,
    },
    /// Fewer: `--update` lowers the record.
    Under {
        may: usize,
    },
    Kept,
}

impl Record {
    pub(crate) fn dir(root: &Path) -> PathBuf {
        root.join("nix").join("design-rules")
    }

    /// Every crate's record, by the crate's name.
    pub(crate) fn load(root: &Path) -> Result<BTreeMap<String, Record>> {
        let dir = Self::dir(root);
        let mut all = BTreeMap::new();
        if !dir.exists() {
            return Ok(all);
        }
        for entry in
            std::fs::read_dir(&dir).with_context(|| format!("cannot list {}", dir.display()))?
        {
            let path = entry?.path();
            if path.extension().is_none_or(|ext| ext != "json") {
                continue;
            }
            let text = std::fs::read_to_string(&path)
                .with_context(|| format!("cannot read {}", path.display()))?;
            let record = serde_json::from_str(&text)
                .with_context(|| format!("{} is not valid", path.display()))?;
            let name = path.file_stem().unwrap_or_default().to_string_lossy();
            all.insert(name.into_owned(), record);
        }
        Ok(all)
    }

    /// Writes the record, or removes the file of a crate that needs none.
    pub(crate) fn save(&self, root: &Path, name: &str) -> Result<()> {
        let dir = Self::dir(root);
        let path = dir.join(format!("{name}.json"));
        if self.allowed.is_empty() && self.old.is_empty() {
            return match std::fs::remove_file(&path) {
                Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                    Err(error).with_context(|| format!("cannot remove {}", path.display()))
                }
                _ => Ok(()),
            };
        }
        std::fs::create_dir_all(&dir).with_context(|| format!("cannot make {}", dir.display()))?;
        let text = serde_json::to_string_pretty(self)? + "\n";
        std::fs::write(&path, text).with_context(|| format!("cannot write {}", path.display()))
    }

    fn allowance(&self, file: &str, rule: DesignRule) -> Option<&Allowance> {
        let rules = self.allowed.iter().filter(|(place, _)| {
            place.as_str() == file || (place.ends_with('/') && file.starts_with(place.as_str()))
        });
        rules
            .filter_map(|(_, rules)| rules.get(rule.name()))
            .next_back()
    }

    /// How many findings of `rule` in `file` are allowed; none for any number.
    fn allowed(&self, file: &str, rule: DesignRule) -> Option<usize> {
        self.allowance(file, rule)
            .map_or(Some(0), |allowance| allowance.most)
    }

    /// How many findings of `rule` in `file` are old ones.
    pub(crate) fn old(&self, file: &str, rule: DesignRule) -> usize {
        let counts = self.old.get(file);
        counts
            .and_then(|counts| counts.get(rule.name()))
            .copied()
            .unwrap_or(0)
    }

    pub(crate) fn standing(&self, file: &str, rule: DesignRule, now: usize) -> Standing {
        let Some(allowed) = self.allowed(file, rule) else {
            return Standing::Kept;
        };
        let may = allowed + self.old(file, rule);
        match now.cmp(&may) {
            std::cmp::Ordering::Greater => Standing::Over { may },
            std::cmp::Ordering::Less => Standing::Under { may },
            std::cmp::Ordering::Equal => Standing::Kept,
        }
    }

    /// Of `now` findings, those no allowance covers.
    pub(crate) fn uncovered(&self, file: &str, rule: DesignRule, now: usize) -> usize {
        self.allowed(file, rule)
            .map_or(0, |allowed| now.saturating_sub(allowed))
    }

    /// The old findings as they are kept.
    pub(crate) fn kept(&self) -> &BTreeMap<String, Counts> {
        &self.old
    }

    /// The old findings of `rule` in the whole crate.
    pub(crate) fn total(&self, rule: DesignRule) -> usize {
        let files = self.old.values();
        files.filter_map(|counts| counts.get(rule.name())).sum()
    }

    /// Records `old` in place of what was there.
    pub(crate) fn set_old(&mut self, old: BTreeMap<String, Counts>) {
        self.old = old;
    }

    /// Allowances that allow nothing: without a reason, or of no rule.
    pub(crate) fn faults(&self) -> impl Iterator<Item = String> {
        self.allowed.iter().flat_map(|(place, rules)| {
            rules.iter().filter_map(move |(rule, allowance)| {
                if allowance.why.trim().is_empty() {
                    Some(format!("{place} may break {rule}, without a reason"))
                } else {
                    (!DesignRule::is_known(rule)).then(|| format!("there is no rule {rule}"))
                }
            })
        })
    }
}
