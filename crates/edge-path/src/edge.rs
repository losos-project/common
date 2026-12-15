//! One edge gateway that answered a scan, and where and how it was found.

use serde::{Deserialize, Serialize};

use crate::{EdgeText, Gateway};

/// Where a candidate came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    /// Found by DNS-SD on the local network.
    Lan,
    /// An opt-in `losos.edgeGateway.registrarUrl`. Never a baked-in default host.
    Configured,
}

/// The tier of a connection (the handbook's `edge-federation.md`, "Three
/// tiers"). A box's own link is secondary or tertiary; primary links join
/// edges to edges, and a box only ever sees them reported.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tier {
    /// Edge to edge: the main cluster.
    Primary,
    /// Box to a local edge gateway: a secondary cluster.
    Secondary,
    /// Box straight to an official edge.
    Tertiary,
}

impl Tier {
    /// The tier an edge has when nothing says otherwise.
    fn secondary() -> Self {
        Tier::Secondary
    }

    /// The tier's name, as the JSON and the env file spell it.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Tier::Primary => "primary",
            Tier::Secondary => "secondary",
            Tier::Tertiary => "tertiary",
        }
    }
}

/// One edge gateway that answered.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Edge {
    /// The advertised instance name (LAN) or the URL's host (configured).
    pub name: String,
    /// Base URL of its registrar API, no trailing slash.
    pub url: String,
    pub source: Source,
    /// The edge passed every gateway check: its TPM shows a published edge
    /// gateway image with its owner's signed passport and the project's fee
    /// addresses. Only such an edge may process trading.
    #[serde(default)]
    pub official: bool,
    /// What the gateway checks concluded, when the edge has a passport to
    /// check and the box ships anchors to check it against.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gateway: Option<Gateway>,
    /// Where this edge's tunnel server listens, `host:port`. `None` when
    /// the box was given no endpoint for it: it can be found but not
    /// tunnelled to.
    #[serde(default)]
    pub tunnel: Option<String>,
    /// The registrar and the tunnel endpoint resolve only to addresses on a
    /// network this box is directly attached to ([`Net::on_own_network`]).
    /// Only such an edge may manage the box.
    ///
    /// [`Net::on_own_network`]: crate::Net::on_own_network
    #[serde(default, rename = "onNetwork")]
    pub on_network: bool,
    /// The tier a link from this box to this edge would be: secondary to a
    /// local edge gateway, tertiary to an official edge.
    #[serde(default = "Tier::secondary")]
    pub tier: Tier,
    /// The secondary cluster the edge says it belongs to, when it is a
    /// gateway in one (`GET /cluster/secondary`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cluster: Option<String>,
    /// The edge's name in that cluster.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub member: Option<String>,
    /// The official cluster an official edge sits in: the load balancer in
    /// front of it, which a ban may name as a whole.
    #[serde(
        default,
        rename = "officialCluster",
        skip_serializing_if = "Option::is_none"
    )]
    pub official_cluster: Option<String>,
    /// How long `GET /health` took, in milliseconds, on the scan that
    /// listed this edge. Absent on an edge that was never probed.
    #[serde(default, rename = "latencyMs", skip_serializing_if = "Option::is_none")]
    pub latency_ms: Option<u32>,
    /// What `/health` named as its version, when its body was JSON with
    /// that field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
}

impl Edge {
    /// An edge found at `url`, before anything was asked of it.
    pub(crate) fn found(name: String, url: String, source: Source, tunnel: Option<String>) -> Self {
        let tier = match source {
            Source::Lan => Tier::Secondary,
            Source::Configured => Tier::Tertiary,
        };
        Edge {
            name,
            url,
            source,
            official: false,
            gateway: None,
            tunnel,
            on_network: false,
            tier,
            cluster: None,
            member: None,
            official_cluster: None,
            latency_ms: None,
            version: None,
        }
    }

    /// This box disabled the edge for tampering.
    #[must_use]
    pub fn disabled(&self) -> bool {
        matches!(self.gateway, Some(Gateway::Disabled { .. }))
    }

    /// The cluster the edge is counted in: the one it named, or for a
    /// gateway that names none, a cluster of its own named by its host.
    #[must_use]
    pub fn cluster_key(&self) -> String {
        match &self.cluster {
            Some(cluster) => cluster.clone(),
            None => self.url.bracketed_host(),
        }
    }

    /// The name the edge goes by inside its cluster.
    pub(crate) fn member_name(&self) -> String {
        self.member.clone().unwrap_or_else(|| self.name.clone())
    }
}
