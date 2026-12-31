//! Days and months out of seconds since 1970, and back.

use alloc::{format, string::String};

/// One second of the UTC calendar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Moment {
    seconds: u64,
    year: u64,
    month: u64,
    day: u64,
}

impl Moment {
    /// Counts from 1 March of the year 0, so that a leap day ends a year.
    #[must_use]
    pub fn at(seconds: u64) -> Moment {
        let days = seconds / 86_400 + 719_468;
        let (era, of_era) = (days / 146_097, days % 146_097);
        let year = (of_era - of_era / 1_460 + of_era / 36_524 - of_era / 146_096) / 365;
        let of_year = of_era - (365 * year + year / 4 - year / 100);
        let from_march = (5 * of_year + 2) / 153;
        let month = if from_march < 10 {
            from_march + 3
        } else {
            from_march - 9
        };
        Moment {
            seconds,
            year: era * 400 + year + u64::from(month <= 2),
            month,
            day: of_year - (153 * from_march + 2) / 5 + 1,
        }
    }

    /// Reads `2026-12-30T22:05:00Z`, its colons plain or as `%3A`.
    #[must_use]
    pub fn parse(text: &str) -> Option<u64> {
        let text = text.replace("%3A", ":");
        let (date, time) = text.strip_suffix('Z')?.split_once('T')?;
        let [year, month, day] = Self::numbers(date, '-')?;
        let [hour, minute, second] = Self::numbers(time, ':')?;
        if year < 1970 || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
            return None;
        }
        let year = year - u64::from(month <= 2);
        let from_march = (month + 9) % 12;
        let of_era = year % 400;
        let of_year = (153 * from_march + 2) / 5 + day - 1;
        let days = year / 400 * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + of_year;
        Some((days - 719_468) * 86_400 + hour * 3600 + minute * 60 + second)
    }

    /// When the storage behind a registry stops taking a signed link: its
    /// `se` parameter. None for a link that does not say.
    #[must_use]
    pub fn end_of_link(link: &str) -> Option<u64> {
        let (_address, query) = link.split_once('?')?;
        let end = query.split('&').find_map(|pair| pair.strip_prefix("se="))?;
        Self::parse(end)
    }

    /// `20261230`.
    #[must_use]
    pub fn date(&self) -> String {
        format!("{}{:02}{:02}", self.year, self.month, self.day)
    }

    /// `20261230T220500Z`.
    #[must_use]
    pub fn stamp(&self) -> String {
        let of_day = self.seconds % 86_400;
        let (hour, minute, second) = (of_day / 3600, of_day / 60 % 60, of_day % 60);
        format!("{}T{hour:02}{minute:02}{second:02}Z", self.date())
    }

    /// `2026-12`.
    #[must_use]
    pub fn month(&self) -> String {
        format!("{}-{:02}", self.year, self.month)
    }

    #[must_use]
    pub fn day_of_month(&self) -> u64 {
        self.day
    }

    fn numbers(text: &str, between: char) -> Option<[u64; 3]> {
        let mut parts = text.splitn(3, between).map(str::parse);
        let mut next = || parts.next()?.ok().filter(|number| *number < 10_000);
        Some([next()?, next()?, next()?])
    }
}
