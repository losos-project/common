//! One scan's inputs turned into an [`EdgeStatus`]: pure, so the whole
//! decision is testable without a resolver or an HTTP client.

use crate::{
    Advert, Described, Edge, EdgeStatus, EdgeText, Gateway, Limit, OfficialPeer, Source, Tier,
};

/// The edges one scan has found so far.
struct Scanned {
    edges: Vec<Edge>,
}

impl Scanned {
    /// The LAN candidates that answered.
    fn lan(browse: Option<&[Advert]>, answered: &impl Fn(&str) -> bool) -> Self {
        let edges = browse
            .map(Advert::candidates)
            .unwrap_or_default()
            .into_iter()
            .filter(|e| answered(&e.url))
            .collect();
        Scanned { edges }
    }

    /// The configured edge, when it answered and the LAN did not list it.
    fn add_configured(
        &mut self,
        url: &str,
        tunnel: Option<&str>,
        answered: &impl Fn(&str) -> bool,
    ) {
        if self.edges.iter().any(|e| e.url == url) || !answered(url) {
            return;
        }
        let tunnel = tunnel
            .map(str::trim)
            .filter(|t| t.is_plain_endpoint())
            .map(str::to_string);
        let edge = Edge::found(url.url_host(), url.to_string(), Source::Configured, tunnel);
        self.edges.push(edge);
    }

    /// Ask each edge what it is. An official edge also names the official
    /// edges it knows of, which are handed back.
    fn classify(&mut self, describe: impl Fn(&str) -> Option<Described>) -> Vec<OfficialPeer> {
        let mut listed = Vec::new();
        for edge in &mut self.edges {
            if let Some(described) = describe(&edge.url) {
                edge.tier = if described.gateway {
                    Tier::Secondary
                } else {
                    Tier::Tertiary
                };
                edge.cluster = described.cluster;
                edge.member = described.member;
                edge.official_cluster = described.official_cluster;
                if !described.gateway {
                    listed.extend(described.officials);
                }
            }
        }
        listed
    }

    /// The listed official edges that answer are in reach too, for the
    /// path rule to spread boxes over and to move to on a ban.
    fn add_peers(&mut self, listed: Vec<OfficialPeer>, answered: &impl Fn(&str) -> bool) {
        for peer in listed.into_iter().take(Limit::Officials.count()) {
            if self.edges.iter().any(|e| e.url == peer.url) || !answered(&peer.url) {
                continue;
            }
            let mut edge = Edge::found(
                peer.url.url_host(),
                peer.url,
                Source::Configured,
                Some(peer.tunnel),
            );
            edge.official_cluster = Some(peer.cluster);
            self.edges.push(edge);
        }
    }

    /// Check every edge as a gateway. Only one that passed may name its
    /// official cluster: a ban may name that cluster, and an edge that
    /// proves nothing could otherwise pass itself off as a member.
    fn vet(&mut self, mut vet: impl FnMut(&str) -> Option<Gateway>) {
        for edge in &mut self.edges {
            edge.gateway = vet(&edge.url);
            edge.official = matches!(edge.gateway, Some(Gateway::Trusted { .. }));
            if !edge.official {
                edge.official_cluster = None;
            }
        }
    }
}

impl EdgeStatus {
    /// What the browse found (`None` when the LAN could not be searched)
    /// and which URLs answered `/health`, as a status. No configured
    /// tunnel endpoint and no edge's word on what it is.
    pub fn assemble(
        browse: Option<&[Advert]>,
        configured_url: Option<&str>,
        answered: impl Fn(&str) -> bool,
        vet: impl FnMut(&str) -> Option<Gateway>,
        now: u64,
    ) -> Self {
        Self::assemble_with(browse, configured_url, None, answered, |_| None, vet, now)
    }

    /// [`EdgeStatus::assemble`] with the configured edge's tunnel endpoint
    /// and `describe`, each answering edge's word on what it is. An edge
    /// that says nothing is a gateway when found on the LAN and an official
    /// edge when configured; an official edge is never a gateway.
    pub fn assemble_with(
        browse: Option<&[Advert]>,
        configured_url: Option<&str>,
        configured_tunnel: Option<&str>,
        answered: impl Fn(&str) -> bool,
        describe: impl Fn(&str) -> Option<Described>,
        vet: impl FnMut(&str) -> Option<Gateway>,
        now: u64,
    ) -> Self {
        let mut scanned = Scanned::lan(browse, &answered);
        let configured_url = configured_url
            .map(|u| u.trim().trim_end_matches('/').to_string())
            .filter(|u| u.is_plain_http_url());
        if let Some(url) = &configured_url {
            scanned.add_configured(url, configured_tunnel, &answered);
        }
        let listed = scanned.classify(describe);
        scanned.add_peers(listed, &answered);
        scanned.vet(vet);
        let mut status = EdgeStatus::found(scanned.edges, browse.is_some(), configured_url);
        status.checked_at = Some(now);
        status
    }
}
