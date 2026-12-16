//! One row of the list: everything about a credential but its value.

use serde::Serialize;

use crate::{Entry, Key, Note, Registry};

/// Who gives a credential its value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    /// The machine makes it.
    Box,
    /// A person gives it.
    Owner,
}

/// One row of the list.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    /// The credential's name.
    pub name: String,
    /// What it belongs to.
    pub app: String,
    /// What it is for.
    pub description: String,
    /// Who gives it its value.
    pub source: Source,
    /// Whether the sealed file is there.
    pub set: bool,
    /// When it last changed, Unix seconds.
    pub updated: Option<u64>,
    /// What it is sealed to.
    pub sealed_with: Key,
    /// The units that read it.
    pub services: Vec<String>,
    /// Whether a person may make a new value here.
    pub rotate: bool,
    /// The page where a person sets it.
    pub pane: Option<String>,
    /// What the boot unit noted about the value it left.
    #[serde(flatten)]
    pub notes: Notes,
}

/// What the boot unit noted, as two flat fields of a [`Status`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Notes {
    /// The old file would not open at boot, so the machine made a new value.
    pub remade: bool,
    /// The machine took the value over from a plaintext file at boot.
    pub adopted: bool,
}

impl Status {
    /// `entry`'s row, read from the store and the boot unit's notes.
    #[must_use]
    pub fn of(registry: &Registry, entry: &Entry) -> Status {
        let meta = std::fs::metadata(registry.sealed(&entry.name)).ok();
        let updated = meta
            .as_ref()
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs());
        let noted = |note| registry.note(note, &entry.name).exists();
        Status {
            name: entry.name.clone(),
            app: entry.app.clone(),
            description: entry.description.clone(),
            source: if entry.format.is_some() {
                Source::Box
            } else {
                Source::Owner
            },
            set: meta.is_some(),
            updated,
            sealed_with: registry.key,
            services: entry.services.clone(),
            rotate: entry.rotate && entry.format.is_some(),
            pane: entry.pane.clone(),
            notes: Notes {
                remade: noted(Note::Remade),
                adopted: noted(Note::Adopted),
            },
        }
    }
}
