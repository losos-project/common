use std::collections::BTreeMap;

use crate::{Check, Expect};

/// Which checks a system must meet, supplied by the caller.
///
/// Every check is [`Expect::Required`] unless the policy says otherwise,
/// so a forgotten entry makes a report stricter, never quieter.
#[derive(Clone, Debug, Default)]
pub struct Policy {
    overrides: BTreeMap<Check, Expect>,
}

impl Policy {
    /// Every check required.
    #[must_use]
    pub fn required() -> Self {
        Self::default()
    }

    /// Set the expectation for one check.
    #[must_use]
    pub fn with(mut self, check: Check, expect: Expect) -> Self {
        self.overrides.insert(check, expect);
        self
    }

    /// The expectation for a check.
    #[must_use]
    pub fn expect(&self, check: Check) -> Expect {
        self.overrides
            .get(&check)
            .copied()
            .unwrap_or(Expect::Required)
    }
}
