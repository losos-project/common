//! The manifest as written, before expansion and checks.

use super::{Access, Limits, Timer};
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Raw {
    pub(super) name: String,
    #[serde(default)]
    pub(super) description: String,
    #[serde(default)]
    pub(super) routes: Vec<RawRoute>,
    #[serde(default)]
    pub(super) files: Vec<RawFileRoot>,
    #[serde(default)]
    pub(super) exec: Vec<RawExec>,
    #[serde(default)]
    pub(super) units: Option<RawUnits>,
    #[serde(default)]
    pub(super) http: Vec<String>,
    #[serde(default)]
    pub(super) locks: Vec<String>,
    #[serde(default)]
    pub(super) timers: Vec<Timer>,
    #[serde(default)]
    pub(super) dispatch: bool,
    #[serde(default)]
    pub(super) limits: Limits,
    #[serde(default)]
    pub(super) config: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct RawRoute {
    pub(super) method: String,
    pub(super) path: String,
    #[serde(default)]
    pub(super) max_body: Option<usize>,
    #[serde(default)]
    pub(super) unguarded: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct RawFileRoot {
    pub(super) path: String,
    pub(super) access: Access,
    #[serde(default)]
    pub(super) chown: Vec<u32>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub(super) enum RawExec {
    Name(String),
    Rule {
        program: String,
        #[serde(default)]
        uids: Vec<u32>,
    },
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct RawUnits {
    pub(super) prefix: String,
    pub(super) programs: Vec<String>,
}
