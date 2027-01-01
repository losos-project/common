//! Taking out of a log line what a terminal would act on.

use alloc::string::String;

use regex::Regex;

/// Strips escape sequences and control characters from a line.
#[derive(Clone, Debug)]
pub(crate) struct Clean(Regex);

impl Clean {
    pub(crate) fn new() -> Self {
        Self(Regex::new(r"\x1b(?:\[[0-?]*[ -/]*[@-~]|[@-Z\\-_])").expect("the pattern is valid"))
    }

    /// `line` with no escape sequences and no control characters but tabs
    /// and newlines, so none can split a secret or hide one.
    pub(crate) fn line(&self, line: &str) -> String {
        let mut out = self.0.replace_all(line, "").into_owned();
        out.retain(|c| !c.is_control() || c == '\t' || c == '\n');
        out
    }
}
