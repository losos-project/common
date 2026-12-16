//! What a checked manifest grants.

use serde::Deserialize;

/// Read only, or read and write.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Access {
    Ro,
    Rw,
}

/// One route the plugin answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Route {
    /// Upper case.
    pub method: String,
    /// `/api/look/widgets/{id}`: literal segments and `{name}` ones.
    pub path: String,
    pub max_body: usize,
    /// The host does not authenticate the call; a front proxy still may.
    /// For what a browser cannot send a token with, like a picture.
    pub unguarded: bool,
}

/// A file or directory the plugin may reach, and how.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileRoot {
    pub path: String,
    pub access: Access,
    /// Uids a written file may be handed to.
    pub chown: Vec<u32>,
}

/// A program the plugin may run, and as whom besides root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecRule {
    /// A bare name looked up on the host's PATH, or an absolute path.
    pub program: String,
    pub uids: Vec<u32>,
}

/// The transient units the plugin may start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Units {
    /// Every unit name starts with this. Always `losos-…-`.
    pub prefix: String,
    pub programs: Vec<String>,
}

/// A timer: `background.tick(name)` every `every` seconds, or once at the
/// start when `every` is absent.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Timer {
    pub name: String,
    #[serde(default)]
    pub every: Option<u64>,
}

/// What one call of the plugin may spend.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields, default)]
pub struct Limits {
    /// Linear memory, MiB.
    #[serde(rename = "memoryMiB")]
    pub memory_mib: u32,
    /// Wall clock for a request or a tick, seconds.
    pub timeout_secs: u32,
    /// Wall clock for a job, seconds.
    pub job_secs: u32,
    /// Jobs of this plugin running at once.
    pub jobs: u32,
}

impl Default for Limits {
    fn default() -> Self {
        Limits {
            memory_mib: 64,
            timeout_secs: 30,
            job_secs: 600,
            jobs: 2,
        }
    }
}
