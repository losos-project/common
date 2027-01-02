//! The last hour and the last day, in short stretches: a ring that forgets
//! what is older.

use alloc::{format, string::String, vec::Vec};
use core::fmt::Write;

use crate::counters::Counter;

/// A ring of `PLACES` stretches, each with `COUNTS` numbers. Times are
/// seconds since 1970.
#[derive(Debug)]
pub struct Recent<const PLACES: usize, const COUNTS: usize> {
    ring: [[u32; COUNTS]; PLACES],
    seconds: u64,
    first: u64,
    newest: u64,
}

/// The last hour for the stats page's chart: requests and failures a minute.
pub type Minutes = Recent<60, 2>;

/// The last day for the stats page's headline: each hour's lookups found
/// here, found nowhere, and on cache.nixos.org.
pub type Hours = Recent<24, 3>;

impl Minutes {
    /// Nothing counted before `now`.
    #[must_use]
    pub fn new(now: u64) -> Self {
        Self::empty(now, 60)
    }

    /// Counts one request in the minute of `now`.
    pub fn add(&mut self, now: u64, failed: bool) {
        self.count(now, [1, u32::from(failed)]);
    }
}

impl Hours {
    /// Nothing counted before `now`.
    #[must_use]
    pub fn new(now: u64) -> Self {
        Self::empty(now, 60 * 60)
    }

    /// Counts one lookup in the hour of `now`. Other requests add nothing.
    pub fn add(&mut self, now: u64, counter: Counter) {
        let lookups = [
            Counter::NarInfoHit,
            Counter::NarInfoMiss,
            Counter::NarInfoUpstream,
        ];
        if lookups.contains(&counter) {
            self.count(now, lookups.map(|lookup| u32::from(lookup == counter)));
        }
    }
}

impl<const PLACES: usize, const COUNTS: usize> Recent<PLACES, COUNTS> {
    fn empty(now: u64, seconds: u64) -> Self {
        Recent {
            ring: [[0; COUNTS]; PLACES],
            seconds,
            first: now / seconds,
            newest: now / seconds,
        }
    }

    /// The ring as a store keeps it: its last stretch, then the numbers.
    #[must_use]
    pub fn to_save(&mut self, now: u64) -> String {
        let json = self.json(now);
        format!("{} {json}", self.newest)
    }

    /// Adds what [`Recent::to_save`] gave, without what is too old by now.
    /// Text that is something else adds nothing.
    pub fn restore(&mut self, saved: &str) {
        let Some((newest, json)) = saved.split_once(' ') else {
            return;
        };
        let (Ok(newest), Ok(list)) = (
            newest.parse::<u64>(),
            serde_json::from_str::<Vec<Vec<u32>>>(json),
        ) else {
            return;
        };
        for (stretch, counts) in (0..=newest).rev().zip(list.into_iter().rev()) {
            if stretch <= self.newest && stretch + Self::places() > self.newest {
                self.add_to(stretch, &counts);
                self.first = self.first.min(stretch);
            }
        }
    }

    /// A list of each stretch's numbers, oldest first, the running one last.
    #[must_use]
    pub fn json(&mut self, now: u64) -> String {
        self.advance(now);
        let oldest = self.newest.saturating_sub(Self::places() - 1);
        let mut json = String::from("[");
        for stretch in oldest.max(self.first)..=self.newest {
            let comma = if json.len() > 1 { "," } else { "" };
            let counts = self.ring[Self::place(stretch)].map(|count| format!("{count}"));
            let _ = write!(json, "{comma}[{}]", counts.join(","));
        }
        json.push(']');
        json
    }

    fn count(&mut self, now: u64, counts: [u32; COUNTS]) {
        self.advance(now);
        self.add_to(self.newest, &counts);
    }

    fn add_to(&mut self, stretch: u64, counts: &[u32]) {
        for (held, count) in self.ring[Self::place(stretch)].iter_mut().zip(counts) {
            *held = held.saturating_add(*count);
        }
    }

    /// Empties the stretches that passed without a request.
    fn advance(&mut self, now: u64) {
        let stretch = now / self.seconds;
        if stretch <= self.newest {
            return;
        }
        let oldest = stretch.saturating_sub(Self::places() - 1);
        for passed in (self.newest + 1).max(oldest)..=stretch {
            self.ring[Self::place(passed)] = [0; COUNTS];
        }
        self.newest = stretch;
    }

    fn places() -> u64 {
        u64::try_from(PLACES).unwrap_or(u64::MAX)
    }

    fn place(stretch: u64) -> usize {
        usize::try_from(stretch % Self::places()).unwrap_or_default()
    }
}
