//! The paths of a release, as `nix path-info --json --json-format 1` says.

use alloc::{collections::BTreeMap, string::String, vec::Vec};

use serde::Deserialize;

use crate::route::Route;

/// What Nix knows about one store path.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PathInfo {
    nar_hash: String,
    nar_size: u64,
    references: Vec<String>,
}

impl PathInfo {
    /// The hash of the path's contents.
    #[must_use]
    pub fn nar_hash(&self) -> &str {
        &self.nar_hash
    }

    /// The size of the unpacked path in bytes.
    #[must_use]
    pub fn nar_size(&self) -> u64 {
        self.nar_size
    }

    /// The paths this one refers to, with a space between them.
    #[must_use]
    pub fn references(&self) -> String {
        self.references.join(" ")
    }
}

/// Everything one release installs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Closure(BTreeMap<String, PathInfo>);

impl Closure {
    /// Reads what Nix printed. None when it is something else, has no
    /// paths, or lacks one of them.
    #[must_use]
    pub fn parse(json: &[u8]) -> Option<Closure> {
        let paths: BTreeMap<String, PathInfo> = serde_json::from_slice(json).ok()?;
        let whole = !paths.is_empty() && paths.keys().all(|path| Self::hash(path).is_some());
        whole.then_some(Closure(paths))
    }

    /// Each path and what is known about it.
    pub fn paths(&self) -> impl Iterator<Item = (&str, &PathInfo)> {
        self.0.iter().map(|(path, info)| (path.as_str(), info))
    }

    /// The hash in a path's name: `/nix/store/<hash>-<name>`.
    #[must_use]
    pub fn hash(path: &str) -> Option<&str> {
        let (hash, _name) = path.rsplit('/').next()?.split_once('-')?;
        Route::is_store_hash(hash).then_some(hash)
    }
}
