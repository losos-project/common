//! An install that stopped, as either system's installer reports it.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::{Limit, LogLines, Report, ReportText, Source, System};

/// What an install that failed left to report.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Failure {
    /// The step's title, as the screen showed it.
    pub step: String,
    /// Which step it was, from 1, and how many there are; `(0, 0)` before
    /// the first.
    pub position: (usize, usize),
    pub message: String,
    /// The tools' output, oldest first.
    pub log: Vec<String>,
}

/// A part of a failure report that one installer adds after the System
/// table, such as what memory did while it ran.
pub trait Section {
    /// The section's text, in at most about `budget` characters.
    #[must_use]
    fn render(&self, budget: usize) -> String;
}

/// No section of its own.
impl Section for () {
    fn render(&self, _budget: usize) -> String {
        String::new()
    }
}

impl Failure {
    /// The same step and message, numbers and devices aside, is the same
    /// failure on every machine.
    #[must_use]
    pub fn fingerprint(&self) -> String {
        self.message.fingerprint_in(&self.step)
    }

    /// The report on `system`: the step, the error, `rows` in the System
    /// table (the disks), `section`, the tools' output and the boot's
    /// warnings in `journal`.
    #[must_use]
    pub fn report<S: Section + ?Sized>(
        &self,
        system: &System,
        rows: &[(&str, &str)],
        section: &S,
        journal: &[String],
    ) -> Report {
        let fingerprint = self.fingerprint();
        let short = self.message.first_line_within(Limit::Subject.chars());
        let title = format!("Installer: {short} [{fingerprint}]");
        let mut body = match self.position {
            (_, 0) => "The install stopped before its first step:\n\n".into(),
            (n, total) => format!(
                "The install stopped at **{}** (step {n} of {total}):\n\n",
                self.step
            ),
        };
        body.push_str(&self.message.quoted());
        body.push_str("\n\n");
        body.push_str(&system.table(rows));
        let remaining = Limit::Body.chars().saturating_sub(body.len() + 600);
        let block = section.render(remaining / 4);
        let remaining = remaining.saturating_sub(block.len());
        body.push_str(&block);
        let summary = format!("Install output ({})", self.log.counted());
        let log = self.log.details(&summary, remaining * 2 / 3);
        let remaining = remaining.saturating_sub(log.len());
        body.push_str(&log);
        body.push_str(&journal.details("Journal warnings and errors from this boot", remaining));
        body.push_str(&Source::Installer.footer(&fingerprint, "failure"));
        Report {
            title: title.redacted(&[]),
            body: body.redacted(&[]),
            fingerprint,
        }
    }
}
