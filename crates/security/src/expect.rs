/// What a system expects of one check, chosen by the caller.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Expect {
    /// The system must meet it; failing is a failure.
    Required,
    /// Good to have; failing is a warning and never lowers the level.
    Optional,
    /// This system cannot have it today; reported, never judged.
    NotApplicable,
}

/// A finding judged against an [`Expect`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Pass,
    /// Required and not met.
    Fail,
    /// Optional and not met.
    Warn,
    /// Not applicable here, whatever it found.
    Skipped,
}

impl Expect {
    /// Judge a finding against this expectation.
    #[must_use]
    pub fn judge(self, met: bool) -> Verdict {
        match (self, met) {
            (Expect::NotApplicable, _) => Verdict::Skipped,
            (_, true) => Verdict::Pass,
            (Expect::Required, false) => Verdict::Fail,
            (Expect::Optional, false) => Verdict::Warn,
        }
    }
}
