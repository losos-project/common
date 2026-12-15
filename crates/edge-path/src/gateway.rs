//! What the box concluded about an edge's passport.

use serde::{Deserialize, Serialize};

/// What the box concluded about one edge's passport.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum Gateway {
    /// Every check passed.
    Trusted {
        /// The owner's PGP user id and key fingerprint.
        owner: String,
        fingerprint: String,
        /// The published image it runs.
        image: String,
        /// The pin of the TLS key it signed: every later request to it is
        /// made with that key pinned.
        #[serde(default, skip_serializing_if = "String::is_empty")]
        tls_key: String,
    },
    /// Not trusted now; asked again next time. `code` is the code of the
    /// gateway check's refusal.
    Refused { code: String, reason: String },
    /// Proved tampered, on this check or an earlier one. Never trusted or
    /// tunnelled through again.
    Disabled {
        code: String,
        reason: String,
        since: u64,
    },
}
