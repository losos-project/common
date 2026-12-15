//! Edges and official clusters the box must not use.

use serde::{Deserialize, Serialize};

/// What is banned: single edges by registrar URL, whole official clusters
/// by name. Read from the file the ban list's source writes once it has
/// checked it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bans {
    #[serde(default)]
    pub edges: Vec<String>,
    #[serde(default)]
    pub clusters: Vec<String>,
}

impl Bans {
    /// Whether the edge at `url`, in official cluster `cluster`, is banned.
    #[must_use]
    pub fn banned(&self, url: &str, cluster: Option<&str>) -> bool {
        let url = url.trim_end_matches('/');
        self.edges.iter().any(|e| e.trim_end_matches('/') == url)
            || cluster.is_some_and(|c| self.clusters.iter().any(|b| b == c))
    }
}
