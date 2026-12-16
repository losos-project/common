/// What a check found, before any policy decides whether it matters.
///
/// Callers map it to their own vocabulary with the [`crate::Check`], for
/// example fwupd's "enabled" or "locked" results.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Finding {
    /// The protection is in place.
    Met,
    /// The file was read and the protection is not in place.
    NotMet,
    /// The file or device that would say does not exist.
    Absent,
    /// It exists but is not usable, such as a TPM 1.2.
    Unsupported,
    /// It exists but could not be read as a value.
    Unknown,
}

impl Finding {
    /// Whether the protection is in place.
    #[must_use]
    pub fn is_met(self) -> bool {
        self == Self::Met
    }
}

/// A finding with the path read and what was found there.
///
/// Every check names where it looked: a verdict without its evidence
/// cannot be argued with, so none is reported without it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Observation {
    finding: Finding,
    evidence: String,
}

impl Observation {
    pub(crate) fn new(finding: Finding, evidence: String) -> Self {
        Self { finding, evidence }
    }

    #[must_use]
    pub fn finding(&self) -> Finding {
        self.finding
    }

    /// The path read and what was found, for example `path: value`.
    #[must_use]
    pub fn evidence(&self) -> &str {
        &self.evidence
    }
}
