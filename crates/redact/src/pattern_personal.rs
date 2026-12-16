//! The patterns for what says who someone is, or where.

use crate::rule::Rule;

impl Rule {
    pub(crate) fn fixed_personal(self) -> Option<&'static str> {
        Some(match self {
            Self::Email => r"[A-Za-z0-9._%+\-]+@[A-Za-z0-9\-]+(?:\.[A-Za-z0-9\-]+)*\.[A-Za-z]{2,}",
            // 13 to 19 digits, optionally in groups split by spaces or dashes.
            Self::Card => r"\b\d(?:[ \-]?\d){12,18}\b",
            // A card as cards print it, whether or not OCR read every digit
            // right, so it is not held to Luhn.
            Self::CardGroups => r"\b\d{4}[ \-]\d{4}[ \-]\d{4}[ \-]\d{1,7}\b",
            Self::Iban => r"\b[A-Z]{2}\d{2}(?: ?[A-Z0-9]{4}){2,7}(?: ?[A-Z0-9]{1,3})?\b",
            // Bech32 Bitcoin addresses and Ethereum addresses; Monero's and
            // legacy Bitcoin's are random enough for the `Run` rule.
            Self::Wallet => r"(?i)\bbc1[a-z0-9]{25,87}\b|\b0x[0-9a-fA-F]{40}\b",
            // A `+`, a country code and 8 to 15 digits in all.
            Self::Phone => r"\+\d{1,3}[ \-.]?\(?\d{1,4}\)?(?:[ \-.]?\d{2,4}){2,5}",
            // Global unicast (2000::/3) with at least three colons, so a time
            // such as 12:30:45 never matches.
            Self::Ipv6 => r"(?i)\b[23][0-9a-f]{3}(?::[0-9a-f]{0,4}){3,7}\b",
            _ => return None,
        })
    }
}
