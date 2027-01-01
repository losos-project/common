//! The rules that look for secrets, each with one regular expression.

use alloc::vec::Vec;

use regex::Regex;

use crate::{Kind, Source, check::Check};

/// One way of recognising a secret.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Rule {
    /// A PEM block.
    Pem,
    /// A header full of cookies.
    Cookie,
    /// `Bearer`, `Basic` or `token` and its credentials.
    Scheme,
    /// Tokens whose prefix says what they are, exactly written.
    Issued,
    /// The password in `scheme://user:password@host`.
    Userinfo,
    /// A `password=…` or `"token":"…"` field.
    Named,
    /// A `--password …` option of a command line.
    Flag,
    /// A JSON web token.
    Jwt,
    /// A word such as "Password:" and the rest of the line.
    Labelled,
    /// AWS access key IDs and Google API keys.
    Known,
    /// Prefixed tokens as OCR reads them, with the separator optional.
    Prefixed,
    /// An email address.
    Email,
    /// A Tor onion address.
    Onion,
    /// A Bitcoin bech32 or Ethereum address.
    Wallet,
    /// Four groups of digits, as a card is printed.
    CardGroups,
    /// 13 to 19 digits that pass Luhn.
    Card,
    /// An IBAN with a valid check.
    Iban,
    /// A phone number in international form.
    Phone,
    /// A public IPv4 address.
    Ipv4,
    /// A global unicast IPv6 address.
    Ipv6,
    /// A run of characters that looks random.
    Run,
    /// A long run of hex.
    Hex,
    /// A long run of base64 with all three classes of character.
    Base64,
}

/// What a rule that only needs a pattern and a check takes from a match.
pub(crate) struct Plain {
    pub(crate) kind: Kind,
    pub(crate) group: usize,
    pub(crate) check: Check,
}

impl Rule {
    /// Every rule, in the order they run. `Hex` and `Base64` come last:
    /// they only take what no other rule has.
    pub(crate) fn all() -> [Self; 23] {
        [
            Self::Pem,
            Self::Cookie,
            Self::Scheme,
            Self::Issued,
            Self::Userinfo,
            Self::Named,
            Self::Flag,
            Self::Jwt,
            Self::Labelled,
            Self::Known,
            Self::Prefixed,
            Self::Email,
            Self::Onion,
            Self::Wallet,
            Self::CardGroups,
            Self::Card,
            Self::Iban,
            Self::Phone,
            Self::Ipv4,
            Self::Ipv6,
            Self::Run,
            Self::Hex,
            Self::Base64,
        ]
    }

    /// The rules for `source` that can find one of `kinds`, compiled.
    pub(crate) fn compile(source: Source, kinds: &[Kind]) -> Vec<(Self, Regex)> {
        Self::all()
            .into_iter()
            .filter(|r| r.applies(source) && r.kinds().iter().any(|k| kinds.contains(k)))
            .map(|r| (r, r.regex(source)))
            .collect()
    }

    /// A screen has no PEM block or log field to read, and a log has no
    /// labelled line to the end or OCR's random runs.
    fn applies(self, source: Source) -> bool {
        match self {
            Self::Pem | Self::Scheme | Self::Named | Self::Flag | Self::Hex | Self::Base64 => {
                source == Source::Log
            }
            Self::Labelled | Self::Run => source == Source::Screen,
            _ => true,
        }
    }

    /// The kinds this rule can find.
    fn kinds(self) -> &'static [Kind] {
        match self {
            Self::Cookie => &[Kind::Cookie],
            Self::Userinfo => &[Kind::Password],
            Self::Named | Self::Flag => &[Kind::Password, Kind::Key],
            Self::Labelled => &[Kind::Password, Kind::Key, Kind::Card, Kind::Iban],
            Self::Email => &[Kind::Email],
            Self::Onion => &[Kind::Onion],
            Self::Wallet => &[Kind::Wallet],
            Self::CardGroups | Self::Card => &[Kind::Card],
            Self::Iban => &[Kind::Iban],
            Self::Phone => &[Kind::Phone],
            Self::Ipv4 | Self::Ipv6 => &[Kind::Address],
            _ => &[Kind::Key],
        }
    }

    /// Whether the rule leaves what another rule has already taken.
    pub(crate) fn fallback(self) -> bool {
        matches!(self, Self::Hex | Self::Base64)
    }

    /// The kind, the group and the check of a rule that needs no more.
    pub(crate) fn plain(self) -> Option<Plain> {
        let (kind, group, check) = match self {
            Self::Pem | Self::Jwt | Self::Known | Self::Hex => (Kind::Key, 0, Check::Always),
            Self::Run => (Kind::Key, 0, Check::Random),
            Self::Base64 => (Kind::Key, 0, Check::Mixed),
            Self::Cookie => (Kind::Cookie, 3, Check::Always),
            Self::Userinfo => (Kind::Password, 1, Check::Always),
            Self::Email => (Kind::Email, 0, Check::Always),
            Self::Onion => (Kind::Onion, 0, Check::Always),
            Self::Wallet => (Kind::Wallet, 0, Check::Always),
            Self::CardGroups => (Kind::Card, 0, Check::Always),
            Self::Card => (Kind::Card, 0, Check::Luhn),
            Self::Iban => (Kind::Iban, 0, Check::Iban),
            Self::Phone => (Kind::Phone, 0, Check::Phone),
            Self::Ipv4 => (Kind::Address, 1, Check::PublicIpv4),
            Self::Ipv6 => (Kind::Address, 0, Check::Always),
            _ => return None,
        };
        Some(Plain { kind, group, check })
    }
}
