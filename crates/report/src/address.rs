//! One word of a log, and whether it says where a machine is.

use alloc::vec::Vec;

/// A word cut out of a line at spaces and punctuation, for redaction.
pub(crate) struct Word<'a>(pub(crate) &'a str);

impl<'a> Word<'a> {
    /// What stands in for the word when it is an address of some kind, and
    /// any `:port` or `/prefix` kept after it.
    pub(crate) fn replacement(&self) -> Option<(&'static str, &'a str)> {
        if self.is_mac() {
            return Some(("[MAC]", ""));
        }
        if let Some(after) = self.ipv4_rest() {
            return Some(("[IP]", after));
        }
        if self.is_ipv6() {
            return Some(("[IP]", ""));
        }
        if self.is_email() {
            return Some(("[e-mail]", ""));
        }
        if let Some(after) = self.hidden_rest() {
            return Some(("[hidden address]", after));
        }
        self.is_long_hex().then_some(("[hex]", ""))
    }

    /// A URL cut into what comes before its host, the host with its port,
    /// and the path: an address in a URL is as much of one as a bare one.
    pub(crate) fn url(&self) -> Option<(&'a str, Word<'a>, &'a str)> {
        let after = self.0.find("://")? + "://".len();
        let authority = self.0[after..].split('/').next().unwrap_or("");
        let host = after + authority.rfind('@').map_or(0, |at| at + 1);
        let path = after + authority.len();
        Some((&self.0[..host], Word(&self.0[host..path]), &self.0[path..]))
    }

    fn is_mac(&self) -> bool {
        let parts: Vec<&str> = self.0.split(':').collect();
        parts.len() == 6
            && parts
                .iter()
                .all(|p| p.len() == 2 && p.bytes().all(|b| b.is_ascii_hexdigit()))
    }

    /// When the word is a Tor or I2P name, the `:port` after it.
    fn hidden_rest(&self) -> Option<&'a str> {
        let (name, after) = self.0.split_at(self.0.rfind(':').unwrap_or(self.0.len()));
        let name = name.to_lowercase();
        [".onion", ".b32.i2p"]
            .iter()
            .any(|end| name.ends_with(end) && !name.contains("://"))
            .then_some(after)
    }

    /// When the word is an IPv4 address, with or without a `:port` or
    /// `/prefix`, what follows the address. Loopback stays: an installer's
    /// own cache is on 127.0.0.1, which says nothing about the machine.
    fn ipv4_rest(&self) -> Option<&'a str> {
        let word = self.0;
        let end = word.find([':', '/']).unwrap_or(word.len());
        let (address, after) = word.split_at(end);
        let octets: Vec<&str> = address.split('.').collect();
        let valid = octets.len() == 4
            && octets
                .iter()
                .all(|o| !o.is_empty() && o.len() <= 3 && o.parse::<u8>().is_ok());
        (valid && octets[0] != "127").then_some(after)
    }

    /// An IPv6 address, bare or in brackets, with or without a `/prefix`;
    /// never `::1`. A clock time has two colons and no group past four
    /// characters, so `12:30:01` stays.
    fn is_ipv6(&self) -> bool {
        let word = self.0.trim_start_matches('[').trim_end_matches(']');
        let address = word.split('/').next().unwrap_or(word);
        if address == "::1" || address == "::" {
            return false;
        }
        let colons = address.matches(':').count();
        let groups_ok = address
            .split(':')
            .all(|g| g.len() <= 4 && g.bytes().all(|b| b.is_ascii_hexdigit()));
        groups_ok && ((address.contains("::") && colons >= 2) || colons >= 5) && address.len() >= 6
    }

    /// A systemd unit's name, whose instance can look like an e-mail
    /// address: `app@2.service`.
    fn is_unit(&self) -> bool {
        let kinds = [
            "service",
            "socket",
            "scope",
            "slice",
            "timer",
            "mount",
            "automount",
            "target",
            "path",
            "swap",
            "device",
        ];
        self.0
            .rsplit_once('.')
            .is_some_and(|(_, kind)| kinds.contains(&kind))
    }

    fn is_email(&self) -> bool {
        !self.is_unit()
            && self.0.split_once('@').is_some_and(|(user, domain)| {
                !user.is_empty()
                    && domain.contains('.')
                    && !domain.starts_with('.')
                    && !domain.ends_with('.')
                    && domain
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || "-.".contains(c))
            })
    }

    /// 32 hex characters or more in one run: a key, a token or a hash that
    /// a program logged. Nix store hashes are not hex, so they stay.
    fn is_long_hex(&self) -> bool {
        let mut run = 0_u8;
        self.0.bytes().any(|b| {
            run = if b.is_ascii_hexdigit() { run + 1 } else { 0 };
            run >= 32
        })
    }
}
