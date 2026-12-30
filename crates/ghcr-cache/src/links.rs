//! Signed links into the registry's storage, kept while they are good.

use std::sync::{Mutex, MutexGuard, PoisonError};

use ghcr_cache_core::{Index, Moment};
use tokio::sync::Semaphore;

use crate::clock::Clock;

pub(crate) struct Links {
    known: Mutex<Index<String>>,
    ahead: Semaphore,
}

impl Links {
    pub(crate) fn new() -> Links {
        Links {
            known: Mutex::new(Index::new(4_000)),
            ahead: Semaphore::new(16),
        }
    }

    pub(crate) fn find(&self, hash: &str) -> Option<String> {
        self.known().find(hash, Clock::now())
    }

    /// Keeps `link` until a minute before it ends, so that a client has
    /// time to start. One that does not say is good for two minutes.
    pub(crate) fn remember(&self, hash: &str, link: &str) {
        let now = Clock::now();
        let end = Moment::end_of_link(link).map_or(now + 120, |end| end.saturating_sub(60));
        self.known().remember(hash, link.to_string(), now, end);
    }

    /// How many links may be fetched at once before anybody asks for them.
    pub(crate) fn ahead(&self) -> &Semaphore {
        &self.ahead
    }

    fn known(&self) -> MutexGuard<'_, Index<String>> {
        self.known.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
