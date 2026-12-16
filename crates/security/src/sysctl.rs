use crate::{Finding, Observation, Root};

/// The checks that read one `/proc/sys` knob against a floor.
pub(crate) struct Sysctl<'a> {
    root: &'a Root,
}

impl<'a> Sysctl<'a> {
    pub(crate) fn new(root: &'a Root) -> Self {
        Self { root }
    }

    /// A knob, written with dots, that must be at or above `minimum`.
    pub(crate) fn at_least(&self, knob: &str, minimum: i64) -> Observation {
        let path = format!("/proc/sys/{}", knob.replace('.', "/"));
        let Some(raw) = self.root.read(&path) else {
            return Observation::new(Finding::Absent, format!("{path}: absent"));
        };
        let finding = match raw.parse::<i64>() {
            Ok(value) if value >= minimum => Finding::Met,
            _ => Finding::NotMet,
        };
        Observation::new(finding, format!("{path}: {raw} (want >= {minimum})"))
    }
}
