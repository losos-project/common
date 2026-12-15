//! The secondary clusters in reach, as the Mesh pane lists them.

use serde::{Deserialize, Serialize};

use crate::{Edge, Tier};

/// One secondary cluster in reach.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClusterView {
    pub name: String,
    /// Its gateways that answered, by name.
    pub gateways: Vec<String>,
}

impl ClusterView {
    /// The secondary clusters among `edges`, by name, each with its
    /// gateways sorted.
    #[must_use]
    pub fn gather(edges: &[Edge]) -> Vec<Self> {
        let mut out: Vec<ClusterView> = Vec::new();
        for edge in edges.iter().filter(|e| e.tier == Tier::Secondary) {
            let key = edge.cluster_key();
            let name = edge.member_name();
            match out.iter_mut().find(|c| c.name == key) {
                Some(cluster) => cluster.gateways.push(name),
                None => out.push(ClusterView {
                    name: key,
                    gateways: vec![name],
                }),
            }
        }
        for cluster in &mut out {
            cluster.gateways.sort();
        }
        out.sort_by(|a, b| a.name.cmp(&b.name));
        out
    }
}
