//! The host's fixed sizes and waits.

use std::time::Duration;

/// Byte counts the host holds every plugin to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bound {
    /// A route's body when its manifest entry does not say.
    DefaultMaxBody,
    /// The most any route may ask for.
    MaxBodyCeiling,
    /// What one plugin's cache may hold.
    CacheBytes,
    /// The most a `files.read` returns.
    MaxRead,
    /// Kept of each of a program's stdout and stderr.
    MaxOutput,
    /// Header bytes read before an HTTP answer's body.
    MaxHead,
    /// `random.bytes` per call.
    RandomBytes,
}

impl Bound {
    #[must_use]
    pub fn bytes(self) -> usize {
        match self {
            Bound::DefaultMaxBody => 256 * 1024,
            Bound::MaxBodyCeiling | Bound::MaxRead => 64 * 1024 * 1024,
            Bound::CacheBytes | Bound::MaxOutput => 16 * 1024 * 1024,
            Bound::MaxHead | Bound::RandomBytes => 64 * 1024,
        }
    }

    #[must_use]
    pub fn bytes_u64(self) -> u64 {
        u64::try_from(self.bytes()).unwrap_or(u64::MAX)
    }
}

/// Waits the host gives when a plugin names none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wait {
    /// One epoch, the resolution of every deadline.
    Epoch,
    /// A program run to completion.
    Exec,
    /// An HTTP exchange, body included.
    Http,
    /// A named lock.
    Lock,
}

impl Wait {
    #[must_use]
    pub fn millis(self) -> u64 {
        match self {
            Wait::Epoch => 50,
            Wait::Exec => 60_000,
            Wait::Http => 30_000,
            Wait::Lock => 10_000,
        }
    }

    #[must_use]
    pub fn duration(self) -> Duration {
        Duration::from_millis(self.millis())
    }
}
