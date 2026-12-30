//! The time of day.

use std::time::{SystemTime, UNIX_EPOCH};

pub(crate) struct Clock;

impl Clock {
    /// Seconds since 1970.
    pub(crate) fn now() -> u64 {
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
        now.unwrap_or_default().as_secs()
    }
}
