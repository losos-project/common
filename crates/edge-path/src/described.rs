//! What an edge says about itself at `GET /cluster/secondary`.

use serde_json::Value;

use crate::{EdgeText, Limit};

/// What an edge says about itself at `GET /cluster/secondary`, the part
/// the box reads.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Described {
    /// It says it is a local edge gateway.
    pub gateway: bool,
    pub cluster: Option<String>,
    pub member: Option<String>,
    /// An official edge's official cluster.
    pub official_cluster: Option<String>,
    /// The official edges it lists, its own cluster's and the others'.
    pub officials: Vec<OfficialPeer>,
}

/// One official edge as another lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfficialPeer {
    pub cluster: String,
    pub url: String,
    pub tunnel: String,
}

impl OfficialPeer {
    /// One entry of an answer's `officials`, kept only when every field is
    /// well formed.
    fn read(entry: &Value) -> Option<Self> {
        let peer = OfficialPeer {
            cluster: entry.get("cluster")?.as_str()?.to_string(),
            url: entry
                .get("url")?
                .as_str()?
                .trim_end_matches('/')
                .to_string(),
            tunnel: entry.get("tunnel")?.as_str()?.to_string(),
        };
        (peer.cluster.is_dns_label()
            && peer.url.is_plain_http_url()
            && peer.tunnel.is_plain_endpoint())
        .then_some(peer)
    }
}

impl Described {
    /// Read an edge's answer. `None` for anything not in the registrar's
    /// shape, which leaves the edge classified by where it was found. Names
    /// are kept only when they are DNS labels: they go into an env file and
    /// onto the admin page.
    #[must_use]
    pub fn parse(body: &str) -> Option<Self> {
        let value: Value = serde_json::from_str(body).ok()?;
        let role = value.get("role")?.as_str()?;
        let label = |key: &str| {
            value
                .get(key)
                .and_then(Value::as_str)
                .filter(|s| s.is_dns_label())
                .map(str::to_string)
        };
        let officials = value
            .get("officials")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(OfficialPeer::read)
            .take(Limit::Officials.count())
            .collect();
        Some(Described {
            gateway: role == "gateway",
            cluster: label("cluster"),
            member: label("member"),
            official_cluster: label("officialCluster"),
            officials,
        })
    }
}
