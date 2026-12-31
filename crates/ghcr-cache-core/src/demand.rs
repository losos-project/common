//! How often each NAR is downloaded, and which will likely be next.

use alloc::{
    collections::BTreeMap,
    string::{String, ToString},
    vec::Vec,
};
use core::fmt::Write;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Asked {
    size: u64,
    hits: u64,
}

/// Downloads per store hash. Every new day halves the counts, so what is
/// no longer asked for gives way to what is.
#[derive(Debug)]
pub struct Demand {
    asked: BTreeMap<String, Asked>,
    day: u64,
    capacity: usize,
}

impl Demand {
    /// Times are seconds since 1970.
    #[must_use]
    pub fn new(capacity: usize, now: u64) -> Demand {
        Demand {
            asked: BTreeMap::new(),
            day: now / 86_400,
            capacity: capacity.max(1),
        }
    }

    /// Counts one download of the NAR of `hash`, `size` bytes long.
    pub fn add(&mut self, hash: &str, size: u64, now: u64) {
        self.fade(now);
        if let Some(asked) = self.asked.get_mut(hash) {
            *asked = Asked {
                size,
                hits: asked.hits + 1,
            };
            return;
        }
        while self.asked.len() >= self.capacity {
            self.halve();
        }
        self.asked.insert(hash.to_string(), Asked { size, hits: 1 });
    }

    /// The hashes worth a place where only `traffic` bytes may leave a day.
    /// A download saves the same wait whatever its size, so the smallest of
    /// those asked for again come first.
    pub fn likeliest(&mut self, traffic: u64, largest: u64, now: u64) -> Vec<String> {
        self.fade(now);
        let mut again: Vec<(&String, &Asked)> = self
            .asked
            .iter()
            .filter(|(_hash, asked)| asked.hits > 1 && asked.size <= largest)
            .collect();
        again.sort_by_key(|(_hash, asked)| (asked.size, u64::MAX - asked.hits));
        let mut left = traffic;
        again
            .into_iter()
            .map_while(|(hash, asked)| {
                left = left.checked_sub(asked.size.saturating_mul(asked.hits))?;
                Some(hash.clone())
            })
            .collect()
    }

    /// The day, then the hash, size and count of the `most` asked for.
    #[must_use]
    pub fn to_save(&self, most: usize) -> String {
        let mut rows: Vec<(&String, &Asked)> = self.asked.iter().collect();
        rows.sort_by_key(|(_hash, asked)| u64::MAX - asked.hits);
        rows.truncate(most);
        let mut saved = self.day.to_string();
        for (hash, asked) in rows {
            let _ = write!(saved, " {hash} {} {}", asked.size, asked.hits);
        }
        saved
    }

    /// Adds what [`Demand::to_save`] gave. Text that is something else adds
    /// nothing.
    pub fn restore(&mut self, saved: &str, now: u64) {
        self.fade(now);
        let mut words = saved.split(' ');
        let Some(Ok(day)) = words.next().map(str::parse::<u64>) else {
            return;
        };
        let faded = u32::try_from(self.day.saturating_sub(day)).unwrap_or(u32::MAX);
        while let (Some(hash), Some(size), Some(hits)) = (words.next(), words.next(), words.next())
        {
            let (Ok(size), Ok(hits)) = (size.parse(), hits.parse::<u64>()) else {
                return;
            };
            let hits = hits.checked_shr(faded).unwrap_or_default();
            if hits == 0 || (self.asked.len() >= self.capacity && !self.asked.contains_key(hash)) {
                continue;
            }
            let asked = self.asked.entry(hash.to_string());
            asked.or_insert(Asked { size, hits: 0 }).hits += hits;
        }
    }

    fn fade(&mut self, now: u64) {
        let today = now / 86_400;
        while self.day < today && !self.asked.is_empty() {
            self.halve();
            self.day += 1;
        }
        self.day = self.day.max(today);
    }

    fn halve(&mut self) {
        self.asked.retain(|_hash, asked| {
            asked.hits /= 2;
            asked.hits > 0
        });
    }
}
