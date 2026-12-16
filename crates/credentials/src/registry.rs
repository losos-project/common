//! The registry: the whole list of credentials, rendered by the system.

use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::{Error, Format, Key};

/// One credential, as the system declares it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    /// The credential's name, its file name in the store.
    pub name: String,
    /// What it belongs to, for grouping: `login`, `mail`, `admin`, ...
    pub app: String,
    /// One English sentence, for a name a page has no words of its own for.
    pub description: String,
    /// How the machine makes it; `None` for a value a person gives.
    pub format: Option<Format>,
    /// The units that read it.
    #[serde(default)]
    pub services: Vec<String>,
    /// The units restarted after a new value; `services` when empty.
    #[serde(default)]
    pub restart: Vec<String>,
    /// Whether a person may make a new value.
    #[serde(default)]
    pub rotate: bool,
    /// The page where a person sets it, for one they give.
    #[serde(default)]
    pub pane: Option<String>,
}

/// The registry file.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Registry {
    /// The directory of sealed files.
    pub store: PathBuf,
    /// Where the boot unit leaves its notes, on `/run`.
    pub runtime_dir: PathBuf,
    /// The key the system declares; see [`Registry::with_used_key`].
    pub key: Key,
    /// Every credential, in the order a page lists them.
    pub entries: Vec<Entry>,
}

/// A note the boot unit leaves about a credential, one empty file per
/// credential under `<runtime_dir>/<note>/`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Note {
    /// The old sealed file would not open, so the boot unit made a new one.
    Remade,
    /// The value was taken over from a plaintext file an older build kept.
    Adopted,
}

impl Note {
    /// The note's directory name.
    #[must_use]
    pub fn dir(self) -> &'static str {
        match self {
            Note::Remade => "remade",
            Note::Adopted => "adopted",
        }
    }
}

impl Registry {
    /// The registry at `path`, or `None` when the build has none.
    ///
    /// # Errors
    /// When the file is there but does not read or parse.
    pub fn read(path: &Path) -> Result<Option<Registry>, Error> {
        match std::fs::read(path) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map(Some)
                .map_err(|e| Error::Parse(path.to_path_buf(), e)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(Error::Read(path.to_path_buf(), e)),
        }
    }

    /// The registry with the key the boot unit actually sealed with, from
    /// `<runtime_dir>/key`: a machine declared to have a TPM that has none
    /// seals to the host key.
    #[must_use]
    pub fn with_used_key(mut self) -> Registry {
        if let Ok(used) = std::fs::read_to_string(self.runtime_dir.join("key"))
            && let Some(key) = Key::from_note(&used)
        {
            self.key = key;
        }
        self
    }

    /// The entry called `name`.
    #[must_use]
    pub fn entry(&self, name: &str) -> Option<&Entry> {
        self.entries.iter().find(|e| e.name == name)
    }

    /// Where `name`'s sealed file is.
    #[must_use]
    pub fn sealed(&self, name: &str) -> PathBuf {
        self.store.join(name)
    }

    /// Where `note` about `name` is.
    #[must_use]
    pub fn note(&self, note: Note, name: &str) -> PathBuf {
        self.runtime_dir.join(note.dir()).join(name)
    }
}
