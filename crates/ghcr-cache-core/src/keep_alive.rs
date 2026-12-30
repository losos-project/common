//! When the proxy asks its own public address, so that a host which stops
//! idle services keeps it running.

use alloc::string::{String, ToString};
use core::ops::Range;

/// The address to ask and the hours of the day, in UTC, to ask it in.
#[derive(Clone, Debug)]
pub struct KeepAlive {
    address: String,
    hours: Range<u64>,
}

impl KeepAlive {
    /// `hours` is `7-19`, from the first hour until the second begins, or
    /// `22-2` over midnight. Hours that cannot be read never ask: a typing
    /// mistake must not use up a host's monthly hours.
    #[must_use]
    pub fn new(address: &str, hours: &str) -> KeepAlive {
        KeepAlive {
            address: address.to_string(),
            hours: Self::read(hours).unwrap_or(0..0),
        }
    }

    fn read(hours: &str) -> Option<Range<u64>> {
        let (first, last) = hours.split_once('-')?;
        let (first, last) = (first.parse().ok()?, last.parse().ok()?);
        (first < 24 && last <= 24).then_some(first..last)
    }

    /// The address to ask at `now`, in seconds since 1970, if any.
    #[must_use]
    pub fn address(&self, now: u64) -> Option<&str> {
        let hour = now / (60 * 60) % 24;
        let (first, last) = (self.hours.start, self.hours.end);
        let inside = if first <= last {
            self.hours.contains(&hour)
        } else {
            hour >= first || hour < last
        };
        Some(self.address.as_str()).filter(|address| inside && !address.is_empty())
    }
}
