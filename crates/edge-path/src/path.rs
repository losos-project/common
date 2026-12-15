//! The edge the box uses, and what choosing it goes by.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::{Bans, Edge, Source, Tier};

/// The edge this box uses, out of everything the scan found: a LAN edge
/// first, an opt-in configured URL when the LAN has none, and `None` when
/// neither answered, which switches every edge-dependent feature off.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EdgePath {
    pub name: String,
    pub url: String,
    pub source: Source,
    /// `host:port` the tunnel dials. Always present: an edge with no
    /// endpoint is never chosen as the path.
    pub tunnel: String,
    /// Secondary through a gateway of the box's cluster, tertiary straight
    /// to an official edge.
    pub tier: Tier,
    /// The secondary cluster the path runs through; `None` on a tertiary one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cluster: Option<String>,
    /// The gateway's name in it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub member: Option<String>,
    /// The official cluster of an official edge.
    #[serde(
        default,
        rename = "officialCluster",
        skip_serializing_if = "Option::is_none"
    )]
    pub official_cluster: Option<String>,
}

impl EdgePath {
    /// The path through `edge`.
    #[must_use]
    pub fn of(edge: &Edge) -> Self {
        EdgePath {
            name: edge.name.clone(),
            url: edge.url.clone(),
            source: edge.source,
            tunnel: edge.tunnel.clone().unwrap_or_default(),
            tier: edge.tier,
            cluster: (edge.tier == Tier::Secondary).then(|| edge.cluster_key()),
            member: edge.member.clone(),
            official_cluster: edge.official_cluster.clone(),
        }
    }
}

/// What [`PathRule::choose`] goes by besides the edges in reach.
#[derive(Debug, Clone, Copy, Default)]
pub struct PathRule<'a> {
    /// The secondary cluster the box belongs to.
    pub member_of: Option<&'a str>,
    /// The registrar URL the box uses now.
    pub current: Option<&'a str>,
    /// The path a live custom domain holds the box to.
    pub hold: Option<&'a EdgePath>,
    /// This box's name, which spreads boxes over the official edges.
    pub seed: &'a str,
    pub bans: Option<&'a Bans>,
}

impl PathRule<'_> {
    /// Rendezvous weight of `url` for `seed` (a box's name): the same seed
    /// ranks the same edges the same way everywhere, and an edge going away
    /// moves only the boxes that were on it.
    #[must_use]
    pub fn weight(seed: &str, url: &str) -> [u8; 32] {
        let mut hasher = Sha256::new();
        hasher.update(seed.as_bytes());
        hasher.update(b"\0");
        hasher.update(url.as_bytes());
        hasher.finalize().into()
    }
}

/// What [`PathRule::choose`] decided.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Chosen {
    pub path: Option<EdgePath>,
    /// The secondary cluster the box belongs to afterwards.
    pub cluster: Option<String>,
    /// The banned edge the box left, when it was on one.
    pub left_banned: Option<String>,
}
