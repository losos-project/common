//! The groups of units a logs page offers, as the system writes them for
//! the services it runs:
//!
//! ```json
//! { "sources": [ { "id": "lososd", "units": ["lososd.service"] },
//!                { "id": "kernel", "kernel": true } ] }
//! ```

use serde::Deserialize;
use std::path::Path;

/// The two groups every list has after its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wide {
    /// Every unit the list names, at once.
    Listed,
    /// The whole journal.
    Everything,
}

impl Wide {
    /// The group's id on the Service list.
    #[must_use]
    pub fn id(self) -> &'static str {
        match self {
            Self::Listed => "losos",
            Self::Everything => "everything",
        }
    }
}

/// One group of the list.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Source {
    pub id: String,
    /// Unit names, globs allowed (`losos-rebuild-*.service`).
    #[serde(default)]
    pub units: Vec<String>,
    /// The kernel's own lines rather than a unit's.
    #[serde(default)]
    pub kernel: bool,
}

/// The list of groups.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Catalogue {
    pub sources: Vec<Source>,
}

/// What a `unit=` asks the journal for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Units {
    /// These units' lines.
    Named(Vec<String>),
    /// The kernel's lines.
    Kernel,
    /// Every line.
    All,
}

impl Catalogue {
    /// A list of one group, `id`, of one unit: the fallback a caller picks
    /// for a missing list.
    #[must_use]
    pub fn single(id: &str, unit: &str) -> Self {
        Self {
            sources: vec![Source {
                id: id.to_string(),
                units: vec![unit.to_string()],
                kernel: false,
            }],
        }
    }

    /// The list in `path`.
    ///
    /// # Errors
    ///
    /// The file could not be read or is not such a list, in words.
    pub fn load(path: &Path) -> Result<Self, String> {
        let bytes = std::fs::read(path).map_err(|e| format!("no unit list: {e}"))?;
        serde_json::from_slice(&bytes).map_err(|e| format!("the unit list could not be read: {e}"))
    }

    /// The ids on the Service list, in its order: the groups, then the two
    /// [`Wide`] ones.
    #[must_use]
    pub fn ids(&self) -> Vec<String> {
        self.sources
            .iter()
            .map(|s| s.id.clone())
            .chain([Wide::Listed, Wide::Everything].map(|w| w.id().to_string()))
            .collect()
    }

    /// What `unit` (an id, or a unit's name) asks for; `None` for something
    /// that is neither.
    #[must_use]
    pub fn resolve(&self, unit: &str) -> Option<Units> {
        if unit == Wide::Everything.id() {
            return Some(Units::All);
        }
        if unit == Wide::Listed.id() {
            let mut all: Vec<String> = Vec::new();
            for u in self.sources.iter().flat_map(|s| &s.units) {
                if !all.contains(u) {
                    all.push(u.clone());
                }
            }
            return Some(Units::Named(all));
        }
        if let Some(s) = self.sources.iter().find(|s| s.id == unit) {
            return Some(if s.kernel {
                Units::Kernel
            } else {
                Units::Named(s.units.clone())
            });
        }
        Self::unit_name(unit).then(|| Units::Named(vec![unit.to_string()]))
    }

    /// Whether `name` can be a systemd unit's name: no glob, no option, no
    /// path. journalctl adds `.service` to one without a type.
    #[must_use]
    pub fn unit_name(name: &str) -> bool {
        (1..=128).contains(&name.len())
            && !name.starts_with(['-', '.'])
            && name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b":_.@-\\".contains(&b))
    }
}
