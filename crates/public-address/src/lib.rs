//! Whether an IP address is on the public internet.
//!
//! A service that connects to an address a stranger gave it must not be led
//! to its own machine or its networks. Check the address that is dialled,
//! after name resolution, not the name.
#![no_std]

use core::net::{IpAddr, Ipv4Addr, Ipv6Addr};

/// The public internet, as a set of addresses.
#[derive(Clone, Copy, Debug)]
pub struct Internet;

impl Internet {
    /// Whether `address` is on the public internet: nothing private, shared,
    /// local, multicast, reserved, for documentation, or a tunnel's address
    /// that can hide one of those.
    #[must_use]
    pub fn contains(address: IpAddr) -> bool {
        match address {
            IpAddr::V4(v4) => Self::contains_v4(v4),
            IpAddr::V6(v6) => {
                Self::embedded(v6).map_or_else(|| Self::unicast(v6), Self::contains_v4)
            }
        }
    }

    /// IANA's IPv4 Special-Purpose Address Registry, and multicast.
    fn contains_v4(address: Ipv4Addr) -> bool {
        !matches!(
            address.octets(),
            [0 | 10 | 127 | 224..=255, ..]
                | [100, 64..=127, ..]
                | [169, 254, ..]
                | [172, 16..=31, ..]
                | [192, 168, ..]
                | [192, 0, 0 | 2, _]
                | [192, 88, 99, _]
                | [198, 18 | 19, ..]
                | [198, 51, 100, _]
                | [203, 0, 113, _]
        )
    }

    /// The IPv4 address that a connection to `address` ends at: IPv4-mapped,
    /// or NAT64's `64:ff9b::/96`, which an IPv6-only network uses for every
    /// IPv4 host.
    fn embedded(address: Ipv6Addr) -> Option<Ipv4Addr> {
        address.to_ipv4_mapped().or_else(|| {
            let [0x64, 0xff9b, 0, 0, 0, 0, high, low] = address.segments() else {
                return None;
            };
            let bits = (u32::from(high) << 16) | u32::from(low);
            Some(Ipv4Addr::from_bits(bits))
        })
    }

    /// Global unicast, `2000::/3`, without its special blocks: protocol
    /// assignments with Teredo (`2001::/23`), documentation, and 6to4, which
    /// carries an IPv4 address of anyone's choosing.
    fn unicast(address: Ipv6Addr) -> bool {
        matches!(address.segments()[0], 0x2000..=0x3fff)
            && !matches!(
                address.segments(),
                [0x2001, 0..=0x1ff | 0xdb8, ..] | [0x2002, ..] | [0x3fff, 0..=0xfff, ..]
            )
    }
}
