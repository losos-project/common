//! Checks and cuts on the names, URLs and endpoints edges hand the box.

use std::net::Ipv6Addr;

/// What the path rule reads out of, and checks on, a piece of text.
pub trait EdgeText {
    /// 1 to 63 lowercase letters, digits and inner hyphens.
    fn is_dns_label(&self) -> bool;
    /// A name [`Edge::cluster_key`](crate::Edge::cluster_key) can give: a
    /// DNS label, or the host of a gateway that names no cluster
    /// (`gw.local`, `[fe80::1]`).
    fn is_cluster_name(&self) -> bool;
    /// `http://` or `https://` and a host, nothing a browser would read as
    /// something else: the URL goes to curl and onto the admin page.
    fn is_plain_http_url(&self) -> bool;
    /// `host:port` as the tunnel takes it: a hostname or IP literal (IPv6
    /// in brackets) and a port, nothing a shell or JSON would misread.
    fn is_plain_endpoint(&self) -> bool;
    /// The host of a URL with its port removed and an IPv6 literal kept in
    /// its brackets, so a port can be appended to it.
    fn bracketed_host(&self) -> String;
    /// The host part of a URL, port included, for naming an edge.
    fn url_host(&self) -> String;
    /// The host of a `host:port` endpoint, an IPv6 literal kept in brackets.
    fn endpoint_host(&self) -> String;
}

impl EdgeText for str {
    fn is_dns_label(&self) -> bool {
        (1..=63).contains(&self.len())
            && !self.starts_with('-')
            && !self.ends_with('-')
            && self
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    }

    fn is_cluster_name(&self) -> bool {
        (1..=253).contains(&self.len())
            && self
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b':' | b'[' | b']'))
    }

    fn is_plain_http_url(&self) -> bool {
        self.strip_prefix("https://")
            .or_else(|| self.strip_prefix("http://"))
            .is_some_and(|rest| {
                !rest.is_empty()
                    && rest.len() <= 253
                    && rest
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b":.-_[]/%".contains(&b))
            })
    }

    fn is_plain_endpoint(&self) -> bool {
        let Some((host, port)) = self.rsplit_once(':') else {
            return false;
        };
        if port.is_empty()
            || !port.bytes().all(|b| b.is_ascii_digit())
            || !port.parse::<u16>().is_ok_and(|p| p != 0)
        {
            return false;
        }
        if let Some(rest) = host.strip_prefix('[') {
            rest.strip_suffix(']').is_some_and(|inner| {
                !inner.is_empty() && inner.len() <= 253 && inner.parse::<Ipv6Addr>().is_ok()
            })
        } else {
            !host.is_empty()
                && host.len() <= 253
                && host
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b".-_".contains(&b))
        }
    }

    fn bracketed_host(&self) -> String {
        let hostport = self.url_host();
        if let Some(end) = hostport.strip_prefix('[').and_then(|h| h.find(']')) {
            return hostport[..end + 2].to_string();
        }
        match hostport.rsplit_once(':') {
            Some((host, port)) if port.parse::<u16>().is_ok() => host.to_string(),
            _ => hostport,
        }
    }

    fn url_host(&self) -> String {
        let rest = self
            .strip_prefix("https://")
            .or_else(|| self.strip_prefix("http://"))
            .unwrap_or(self);
        rest.split('/').next().unwrap_or(rest).to_string()
    }

    fn endpoint_host(&self) -> String {
        self.rsplit_once(':')
            .map_or(self, |(host, _)| host)
            .to_string()
    }
}
