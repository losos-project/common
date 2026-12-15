//! The box's own networks. Management is for an edge beside the box, never
//! one out on the internet, and an advert's records may name any host. So an
//! edge counts as on the box's network only when every address it resolves
//! to is inside a prefix the box has on an interface (no router in between)
//! and every IPv4 one is private.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use crate::{EdgeStatus, EdgeText, Source};

/// A prefix the box is attached to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Net {
    pub addr: IpAddr,
    pub len: u8,
}

impl Net {
    /// Whether `ip` is inside this prefix.
    #[must_use]
    pub fn contains(&self, ip: IpAddr) -> bool {
        match (self.addr, ip) {
            (IpAddr::V4(net), IpAddr::V4(addr)) if self.len <= 32 => {
                let mask = u32::MAX.checked_shl(32 - u32::from(self.len)).unwrap_or(0);
                u32::from(net) & mask == u32::from(addr) & mask
            }
            (IpAddr::V6(net), IpAddr::V6(addr)) if self.len <= 128 => {
                let mask = u128::MAX
                    .checked_shl(128 - u32::from(self.len))
                    .unwrap_or(0);
                u128::from(net) & mask == u128::from(addr) & mask
            }
            _ => false,
        }
    }

    /// The IPv4 prefixes of `/proc/net/route` that have no gateway: the
    /// networks on the box's own links, default route and loopback left out.
    #[must_use]
    pub fn from_proc_route(text: &str) -> Vec<Net> {
        let hex = |s: &str| u32::from_str_radix(s, 16).ok().map(u32::from_be);
        text.lines()
            .skip(1)
            .filter_map(|line| {
                let fields: Vec<&str> = line.split_whitespace().collect();
                let iface = fields.first()?;
                let dest = hex(fields.get(1)?)?;
                let gateway = hex(fields.get(2)?)?;
                let mask = hex(fields.get(7)?)?;
                let len = u8::try_from(mask.count_ones()).ok()?;
                (*iface != "lo" && gateway == 0 && len > 0).then(|| Net {
                    addr: IpAddr::V4(Ipv4Addr::from(dest)),
                    len,
                })
            })
            .collect()
    }

    /// The IPv6 prefixes of `/proc/net/if_inet6` (address, prefix length
    /// per interface), loopback left out.
    #[must_use]
    pub fn from_if_inet6(text: &str) -> Vec<Net> {
        text.lines()
            .filter_map(|line| {
                let fields: Vec<&str> = line.split_whitespace().collect();
                let (addr, len, iface) = (fields.first()?, fields.get(2)?, fields.get(5)?);
                let addr = u128::from_str_radix(addr, 16).ok()?;
                let len = u8::from_str_radix(len, 16).ok()?;
                (*iface != "lo" && len > 0).then(|| Net {
                    addr: IpAddr::V6(Ipv6Addr::from(addr)),
                    len,
                })
            })
            .collect()
    }

    /// An IPv4 address only a local network uses. IPv6 needs no such
    /// check: a global prefix on the box's own link is still that link.
    #[must_use]
    pub fn private_v4(ip: Ipv4Addr) -> bool {
        ip.is_private() || ip.is_link_local()
    }

    /// Every one of `addrs` is on one of `nets`, and an IPv4 one is private
    /// besides: a box on a public subnet shares it with strangers.
    #[must_use]
    pub fn on_own_network(addrs: &[IpAddr], nets: &[Net]) -> bool {
        !addrs.is_empty()
            && addrs.iter().all(|addr| {
                let local = match addr {
                    IpAddr::V4(v4) => Self::private_v4(*v4),
                    IpAddr::V6(_) => true,
                };
                local && nets.iter().any(|n| n.contains(*addr))
            })
    }
}

impl EdgeStatus {
    /// Mark the LAN edges whose registrar and tunnel endpoint resolve onto
    /// the box's own networks. `resolve` takes a host (no port, no
    /// brackets) and gives its addresses.
    pub fn mark_on_network(&mut self, nets: &[Net], resolve: impl Fn(&str) -> Vec<IpAddr>) {
        for edge in &mut self.edges {
            let hosts = std::iter::once(edge.url.bracketed_host())
                .chain(edge.tunnel.as_deref().map(EdgeText::endpoint_host));
            edge.on_network = edge.source == Source::Lan
                && hosts.into_iter().all(|host| {
                    let bare = host.trim_start_matches('[').trim_end_matches(']');
                    Net::on_own_network(&resolve(bare), nets)
                });
        }
    }
}
