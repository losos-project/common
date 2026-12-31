//! How much may leave the bucket in a month.

use crate::moment::Moment;

/// A month's traffic, spread over its days: a busy day cannot use up what
/// the rest of the month needs, and a quiet one leaves its share to them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Allowance {
    monthly: u64,
}

impl Allowance {
    #[must_use]
    pub fn new(monthly: u64) -> Allowance {
        Allowance { monthly }
    }

    #[must_use]
    pub fn daily(self) -> u64 {
        self.monthly / 31
    }

    /// Whether `more` bytes may leave today when `used` left this month.
    #[must_use]
    pub fn covers(self, used: u64, more: u64, now: u64) -> bool {
        let until_tonight = self.daily() * Moment::at(now).day_of_month();
        used.saturating_add(more) <= until_tonight
    }
}
