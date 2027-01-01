//! What a string in the code takes for granted: an address on a network, a
//! path of one machine, or a colour. And a check mark that it draws.

use std::net::IpAddr;

use super::rule::DesignRule;

/// One string literal.
pub(crate) struct Literal<'a>(&'a str);

impl<'a> Literal<'a> {
    pub(crate) fn new(text: &'a str) -> Literal<'a> {
        Literal(text)
    }

    /// The rule the string breaks by what it is, whatever it is for.
    pub(crate) fn breaks(&self) -> Option<DesignRule> {
        if self.is_color() {
            Some(DesignRule::FixedColor)
        } else if self.holds_address() {
            Some(DesignRule::HardcodedAddress)
        } else if self.is_path() {
            Some(DesignRule::HardcodedPath)
        } else if self.is_check_mark() {
            Some(DesignRule::TickBox)
        } else {
            None
        }
    }

    /// `#rrggbb` or `#rrggbbaa`. Three digits are left alone: `#123` is as
    /// often an issue.
    fn is_color(&self) -> bool {
        self.0.strip_prefix('#').is_some_and(|digits| {
            matches!(digits.len(), 6 | 8) && digits.chars().all(|digit| digit.is_ascii_hexdigit())
        })
    }

    /// A check mark as a letter, or the name of its icon.
    fn is_check_mark(&self) -> bool {
        self.0.contains(['✓', '✔', '☑', '✅']) || self.0.starts_with("object-select")
    }

    fn holds_address(&self) -> bool {
        self.0.parse::<IpAddr>().is_ok_and(Self::is_a_place)
            || ["http://", "https://", "ws://", "wss://"]
                .iter()
                .any(|scheme| self.0.split(scheme).skip(1).any(Self::names_a_host))
    }

    /// Whether `address` is a computer's, and not a word for this one or any.
    fn is_a_place(address: IpAddr) -> bool {
        !address.is_loopback() && !address.is_unspecified() && !address.is_multicast()
    }

    /// Whether what follows `scheme://` starts with a host written out. A
    /// namespace or a document type is a name and no address, and the hosts
    /// of `example` are nobody's.
    fn names_a_host(rest: &str) -> bool {
        let ends = [' ', '"', '\'', ')', '<', '>', '\n'];
        let address = rest.split(ends).next().unwrap_or_default();
        let (host, path) = address.split_once('/').unwrap_or((address, ""));
        let host = host.split(['?', '#']).next().unwrap_or_default();
        let name = matches!(host, "www.w3.org" | "www.freedesktop.org")
            || path.starts_with("DTDs/")
            || path.starts_with("xmlns/");
        let labels: Vec<&str> = host.rsplit('.').collect();
        !name
            && !matches!(labels[..], ["example", ..] | [_, "example", ..])
            && !host.contains(['{', '*', '…'])
            && host.starts_with(|first: char| first.is_ascii_alphanumeric() || first == '[')
    }

    /// Whether the string is where every system keeps something, so that a
    /// program reads it there to ask the system.
    fn is_standard(&self) -> bool {
        matches!(
            self.0,
            "/bin/sh"
                | "/etc/group"
                | "/etc/hostname"
                | "/etc/hosts"
                | "/etc/localtime"
                | "/etc/machine-id"
                | "/etc/os-release"
                | "/etc/passwd"
                | "/etc/resolv.conf"
                | "/etc/xdg"
                | "/usr/local/share:/usr/share"
        )
    }

    /// An absolute path outside /proc, /sys and /dev, which are the kernel's
    /// interface and the same on every Linux. A sentence is no path.
    fn is_path(&self) -> bool {
        let Some(path) = self.0.strip_prefix('/') else {
            return false;
        };
        if self.is_standard() || self.0.contains(char::is_whitespace) {
            return false;
        }
        let first = path.split(['/', ':']).next().unwrap_or_default();
        matches!(
            first,
            "bin"
                | "boot"
                | "etc"
                | "home"
                | "lib"
                | "lib64"
                | "media"
                | "mnt"
                | "nix"
                | "opt"
                | "persist"
                | "root"
                | "run"
                | "sbin"
                | "srv"
                | "tmp"
                | "usr"
                | "var"
        )
    }
}
