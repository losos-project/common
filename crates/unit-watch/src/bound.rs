//! The fixed numbers of watching, as enums rather than constants.

use std::time::Duration;

/// How much of a log is read and shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u64)]
pub enum LogBound {
    /// Characters of a line a page shows before it is a wall of text.
    LineChars = 240,
    /// Bytes at the end of the log that are read: it grows to megabytes,
    /// and only its last line is used.
    WindowBytes = 4096,
}

impl LogBound {
    /// The bound as a number.
    #[must_use]
    pub const fn value(self) -> u64 {
        self as u64
    }
}

/// How long the watcher waits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum Patience {
    /// Seconds between two polls.
    PollSeconds = 2,
    /// Polls in a row that may make no sense before the unit counts as
    /// gone: thirty seconds, covering a unit not yet visible right after
    /// `systemd-run` returned, and a `systemctl` that will not run.
    UnknownPolls = 15,
}

impl Patience {
    /// The number.
    #[must_use]
    pub const fn count(self) -> u32 {
        self as u32
    }

    /// The gap between two polls.
    #[must_use]
    pub fn interval() -> Duration {
        Duration::from_secs(u64::from(Patience::PollSeconds.count()))
    }
}
