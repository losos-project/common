//! How long a hosted database that sleeps when idle was kept awake today.

/// Such a database is free, or cheap, for so many hours a month, and falls
/// asleep five minutes after it was last asked.
#[derive(Debug, Default)]
pub struct Awake {
    day: u64,
    spent: u64,
    until: u64,
}

impl Awake {
    /// Whether it may be asked at `now`: at any time for the first ten hours
    /// of a day, and then once an hour.
    #[must_use]
    pub fn may_wake(&self, now: u64) -> bool {
        let fresh_day = now / 86_400 != self.day;
        fresh_day || self.spent < 36_000 || now >= self.until + 3_300
    }

    /// It was asked at `now`.
    pub fn woken(&mut self, now: u64) {
        if now / 86_400 != self.day {
            self.day = now / 86_400;
            self.spent = 0;
        }
        self.spent += (now + 300).saturating_sub(self.until.max(now));
        self.until = now + 300;
    }
}
