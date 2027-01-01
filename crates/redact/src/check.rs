//! The checks that keep a pattern from hiding what only looks like a secret.

use alloc::vec::Vec;

use crate::random::Token;

/// What a match must pass after its pattern.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Check {
    /// Nothing more: the pattern is enough.
    Always,
    /// The digits pass the Luhn check every card number does.
    Luhn,
    /// A valid IBAN (ISO 13616: mod 97).
    Iban,
    /// A phone number's 8 to 15 digits.
    Phone,
    /// An IPv4 address on the internet.
    PublicIpv4,
    /// A token that looks random rather than written.
    Random,
    /// Upper case, lower case and digits all at once.
    Mixed,
}

impl Check {
    pub(crate) fn passes(self, text: &str) -> bool {
        match self {
            Self::Always => true,
            Self::Luhn => Self::luhn(text),
            Self::Iban => Self::iban(text),
            Self::Phone => (8..=15).contains(&text.chars().filter(char::is_ascii_digit).count()),
            Self::PublicIpv4 => Self::public_ipv4(text),
            Self::Random => Token(text).looks_random(),
            Self::Mixed => {
                if Self::store_name(text) {
                    return false;
                }
                let any = |f: fn(&u8) -> bool| text.bytes().any(|b| f(&b));
                any(u8::is_ascii_uppercase)
                    && any(u8::is_ascii_lowercase)
                    && any(u8::is_ascii_digit)
            }
        }
    }

    /// A Nix store path's hash and name: `0c7r…m6p-NetworkManager-1`.
    fn store_name(text: &str) -> bool {
        let base32 = |byte: u8| byte.is_ascii_digit() || byte.is_ascii_lowercase();
        text.split_once('-')
            .is_some_and(|(hash, _)| hash.len() == 32 && hash.bytes().all(base32))
    }

    fn luhn(s: &str) -> bool {
        let digits: Vec<u32> = s.chars().filter_map(|c| c.to_digit(10)).collect();
        if !(13..=19).contains(&digits.len()) {
            return false;
        }
        let sum: u32 = digits
            .iter()
            .rev()
            .enumerate()
            .map(|(i, &d)| match i % 2 {
                0 => d,
                _ if d * 2 > 9 => d * 2 - 9,
                _ => d * 2,
            })
            .sum();
        sum.is_multiple_of(10)
    }

    fn iban(s: &str) -> bool {
        let compact: Vec<char> = s.chars().filter(|c| !c.is_whitespace()).collect();
        if !(15..=34).contains(&compact.len()) {
            return false;
        }
        let mut rest = 0u32;
        for c in compact[4..].iter().chain(&compact[..4]) {
            let Some(n) = c.to_digit(36) else {
                return false;
            };
            rest = if n < 10 {
                (rest * 10 + n) % 97
            } else {
                (rest * 100 + n) % 97
            };
        }
        rest == 1
    }

    /// Not loopback, private, link-local or unspecified: numbers that say
    /// nothing about anyone.
    fn public_ipv4(s: &str) -> bool {
        let parts: Vec<u32> = s.split('.').filter_map(|p| p.parse().ok()).collect();
        let [a, b, _, _] = parts[..] else {
            return false;
        };
        if parts.iter().any(|&p| p > 255) {
            return false;
        }
        !matches!(
            (a, b),
            (0 | 10 | 127 | 255, _) | (169, 254) | (192, 168) | (172, 16..=31)
        )
    }
}
