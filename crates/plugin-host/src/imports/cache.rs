//! A plugin's `cache`: entries with an expiry, the oldest written going
//! first past [`Bound::CacheBytes`].

use crate::bound::Bound;
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// One entry: the value, when it expires, and when it was written.
struct Entry {
    value: Vec<u8>,
    expires: Option<Instant>,
    seq: u64,
}

/// One plugin's cache.
#[derive(Default)]
pub struct Cache {
    entries: HashMap<String, Entry>,
    bytes: usize,
    seq: u64,
}

impl Cache {
    /// The value, unless it is missing or expired.
    pub fn get(&mut self, key: &str) -> Option<Vec<u8>> {
        let expired = self
            .entries
            .get(key)?
            .expires
            .is_some_and(|at| Instant::now() >= at);
        if expired {
            self.remove(key);
            return None;
        }
        self.entries.get(key).map(|e| e.value.clone())
    }

    /// Keep `value` under `key` for `ttl`, or until evicted. A value larger
    /// than the whole cache is not kept.
    pub fn set(&mut self, key: &str, value: Vec<u8>, ttl: Option<Duration>) {
        let cap = Bound::CacheBytes.bytes();
        self.remove(key);
        if value.len() + key.len() > cap {
            return;
        }
        while self.bytes + value.len() + key.len() > cap {
            let Some(oldest) = self
                .entries
                .iter()
                .min_by_key(|(_, e)| e.seq)
                .map(|(k, _)| k.clone())
            else {
                break;
            };
            self.remove(&oldest);
        }
        self.seq += 1;
        self.bytes += value.len() + key.len();
        let expires = ttl.map(|t| Instant::now() + t);
        let seq = self.seq;
        self.entries.insert(
            key.to_string(),
            Entry {
                value,
                expires,
                seq,
            },
        );
    }

    pub fn remove(&mut self, key: &str) {
        if let Some(e) = self.entries.remove(key) {
            self.bytes -= e.value.len() + key.len();
        }
    }

    /// Bytes held, keys included.
    #[must_use]
    pub fn bytes(&self) -> usize {
        self.bytes
    }
}
