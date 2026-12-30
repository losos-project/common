//! The last hour, minute by minute, for the stats page's chart.

use alloc::{format, string::String, vec::Vec};
use core::fmt::Write;

#[derive(Clone, Copy, Debug, Default)]
struct Minute {
    requests: u32,
    failed: u32,
}

/// A ring of sixty minutes. Times are seconds since 1970.
#[derive(Debug)]
pub struct Minutes {
    ring: [Minute; 60],
    first: u64,
    newest: u64,
}

impl Minutes {
    /// Nothing counted before `now`.
    #[must_use]
    pub fn new(now: u64) -> Self {
        Minutes {
            ring: [Minute::default(); 60],
            first: now / 60,
            newest: now / 60,
        }
    }

    /// The hour as a store keeps it: its last minute, then the numbers.
    #[must_use]
    pub fn to_save(&mut self, now: u64) -> String {
        let json = self.json(now);
        format!("{} {json}", self.newest)
    }

    /// Adds what [`Minutes::to_save`] gave, without what is over an hour
    /// old. Text that is something else adds nothing.
    pub fn restore(&mut self, saved: &str) {
        let Some((newest, json)) = saved.split_once(' ') else {
            return;
        };
        let (Ok(newest), Ok(list)) = (
            newest.parse::<u64>(),
            serde_json::from_str::<Vec<[u32; 2]>>(json),
        ) else {
            return;
        };
        for (minute, [requests, failed]) in (0..=newest).rev().zip(list.into_iter().rev()) {
            if minute <= self.newest && minute + 60 > self.newest {
                let held = &mut self.ring[Self::place(minute)];
                held.requests = held.requests.saturating_add(requests);
                held.failed = held.failed.saturating_add(failed);
                self.first = self.first.min(minute);
            }
        }
    }

    /// Counts one request in the minute of `now`.
    pub fn add(&mut self, now: u64, failed: bool) {
        self.advance(now);
        let minute = &mut self.ring[Self::place(self.newest)];
        minute.requests = minute.requests.saturating_add(1);
        minute.failed = minute.failed.saturating_add(u32::from(failed));
    }

    /// `[[requests, failed], ...]`, oldest first, the running minute last.
    #[must_use]
    pub fn json(&mut self, now: u64) -> String {
        self.advance(now);
        let mut json = String::from("[");
        for minute in self.newest.saturating_sub(59).max(self.first)..=self.newest {
            let Minute { requests, failed } = self.ring[Self::place(minute)];
            let comma = if json.len() > 1 { "," } else { "" };
            let _ = write!(json, "{comma}[{requests},{failed}]");
        }
        json.push(']');
        json
    }

    /// Empties the minutes that passed without a request.
    fn advance(&mut self, now: u64) {
        let minute = now / 60;
        if minute <= self.newest {
            return;
        }
        for passed in (self.newest + 1).max(minute.saturating_sub(59))..=minute {
            self.ring[Self::place(passed)] = Minute::default();
        }
        self.newest = minute;
    }

    fn place(minute: u64) -> usize {
        usize::try_from(minute % 60).unwrap_or_default()
    }
}
