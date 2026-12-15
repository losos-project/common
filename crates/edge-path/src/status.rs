//! What the last scan found: the `GET /api/edge` contract.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{Chosen, ClusterView, Edge, EdgePath, PathRule, Tier};

/// What the last scan found. The JSON shape is the `GET /api/edge` contract.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EdgeStatus {
    /// At least one edge answered. The one bit the sharing gate reads.
    pub reachable: bool,
    /// At least one *official* edge answered. The one bit the market reads.
    #[serde(default)]
    pub official: bool,
    /// Every edge that answered, LAN first.
    pub edges: Vec<Edge>,
    /// Whether the LAN could be searched at all. False means the resolver
    /// could not be asked, which the UI says rather than claiming the
    /// network is empty.
    pub lan_searched: bool,
    /// The configured URL, when there is one, so the UI can name what was
    /// tried when nothing answered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub configured_url: Option<String>,
    /// Unix seconds of the scan this describes. `None` before the first.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checked_at: Option<u64>,
    /// The edge the box uses, derived from `edges` by [`PathRule::choose`].
    #[serde(default)]
    pub path: Option<EdgePath>,
    /// The secondary clusters in reach.
    #[serde(default)]
    pub clusters: Vec<ClusterView>,
    /// The secondary cluster this box belongs to, kept while none of its
    /// gateways answers, so a box never moves its own membership.
    #[serde(default)]
    pub cluster: Option<String>,
    /// The registrar URL a live custom domain holds this box to, if any. A
    /// ban breaks the hold, which then follows the box to its new edge.
    #[serde(default)]
    pub held: Option<String>,
    /// The banned edge this box moved off on the last choice, if it did.
    #[serde(default)]
    pub left_banned: Option<String>,
}

impl EdgeStatus {
    /// Nothing found, nothing searched: the state before the first scan.
    #[must_use]
    pub fn unknown() -> Self {
        EdgeStatus {
            reachable: false,
            official: false,
            edges: Vec::new(),
            lan_searched: false,
            configured_url: None,
            checked_at: None,
            path: None,
            clusters: Vec::new(),
            cluster: None,
            held: None,
            left_banned: None,
        }
    }

    /// A scan that found `edges`. `reachable` is derived, never set apart
    /// from the list, so the two cannot disagree.
    #[must_use]
    pub fn found(edges: Vec<Edge>, lan_searched: bool, configured_url: Option<String>) -> Self {
        let Chosen { path, cluster, .. } = PathRule::default().choose(&edges);
        EdgeStatus {
            reachable: !edges.is_empty(),
            official: edges.iter().any(|e| e.official),
            path,
            clusters: ClusterView::gather(&edges),
            cluster,
            held: None,
            left_banned: None,
            edges,
            lan_searched,
            configured_url,
            checked_at: None,
        }
    }

    /// Choose the path again by `rule`. A hold a ban broke follows the
    /// box: `held` names the edge it moved to.
    pub fn route(&mut self, rule: &PathRule<'_>) {
        let chosen = rule.choose(&self.edges);
        let hold_broken = rule
            .hold
            .is_some_and(|h| chosen.left_banned.as_deref() == Some(h.url.as_str()));
        self.held = match rule.hold {
            Some(_) if hold_broken => chosen.path.as_ref().map(|p| p.url.clone()),
            Some(hold) => Some(hold.url.clone()),
            None => None,
        };
        self.path = chosen.path;
        self.cluster = chosen.cluster;
        self.left_banned = chosen.left_banned;
    }

    /// A local edge gateway (secondary tier) is among the edges that
    /// answered. Sharing locally goes only through one of those.
    #[must_use]
    pub fn local_gateway(&self) -> bool {
        self.edges.iter().any(|e| e.tier == Tier::Secondary)
    }

    /// The status as `GET /api/edge` answers it.
    #[must_use]
    pub fn to_json(&self) -> Value {
        json!({
            "reachable": self.reachable,
            "official": self.official,
            "edges": self.edges,
            "lanSearched": self.lan_searched,
            "configuredUrl": self.configured_url,
            "checkedAt": self.checked_at,
            "path": self.path,
            "clusters": self.clusters,
            "cluster": self.cluster,
            "held": self.held,
            "leftBanned": self.left_banned,
            "localGateway": self.local_gateway(),
        })
    }
}
