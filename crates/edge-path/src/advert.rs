//! What an edge advertises over DNS-SD.

use crate::{Edge, EdgeText, Source, TunnelPort};

/// One resolved DNS-SD instance, out of a `ResolveService` reply.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Advert {
    pub name: String,
    /// The SRV record's target host, without its final dot.
    pub host: String,
    /// One address of that host, as text: IPv4 when it has one.
    pub address: String,
    pub port: u16,
    /// The `url=` TXT value, when the edge published one.
    pub url: Option<String>,
    /// The `tunnel=` TXT value, when the edge published one.
    pub tunnel: Option<String>,
}

impl Advert {
    /// The registrar URL this advert points at: the published `url=` when it
    /// is plain http(s), else `http://<address>:<port>`. IPv6 literals get
    /// their brackets.
    #[must_use]
    pub fn registrar_url(&self) -> String {
        if let Some(url) = self.url.as_deref().filter(|u| u.is_plain_http_url()) {
            return url.trim_end_matches('/').to_string();
        }
        if self.address.contains(':') {
            format!("http://[{}]:{}", self.address, self.port)
        } else {
            format!("http://{}:{}", self.address, self.port)
        }
    }

    /// The advertised tunnel endpoint when it is well formed, else the
    /// registrar's host on the default port.
    fn tunnel_endpoint(&self, url: &str) -> String {
        self.tunnel
            .as_deref()
            .filter(|t| t.is_plain_endpoint())
            .map_or_else(
                || format!("{}:{}", url.bracketed_host(), TunnelPort::Default.number()),
                str::to_string,
            )
    }

    /// One candidate per registrar URL, in the order seen. Two edges on one
    /// LAN are two candidates; one edge seen over two interfaces is one.
    #[must_use]
    pub fn candidates(adverts: &[Advert]) -> Vec<Edge> {
        let mut out: Vec<Edge> = Vec::new();
        for advert in adverts {
            let url = advert.registrar_url();
            if out.iter().any(|e| e.url == url) {
                continue;
            }
            let tunnel = advert.tunnel_endpoint(&url);
            out.push(Edge::found(
                advert.name.clone(),
                url,
                Source::Lan,
                Some(tunnel),
            ));
        }
        out
    }
}
