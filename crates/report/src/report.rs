//! A report as it is shown and sent, and the sizes and words around it.

use alloc::format;
use alloc::string::String;

use crate::ReportText;

/// Sizes a report keeps to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Limit {
    /// GitHub refuses an issue body over 65536 characters; this leaves room
    /// for the note the person adds.
    Body,
    /// A title's subject, before the fingerprint.
    Subject,
}

impl Limit {
    /// The limit, in characters.
    #[must_use]
    pub fn chars(self) -> usize {
        match self {
            Self::Body => 60_000,
            Self::Subject => 72,
        }
    }
}

/// Which program sends a report, for the line at its end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// A `LosOS` box.
    Box,
    /// `LosOS` Desktop.
    Desktop,
    /// The installer of either.
    Installer,
}

impl Source {
    /// The report's last line: who sent it, and that the same `what`
    /// (`problem`, `failure`) lands on the same issue.
    #[must_use]
    pub fn footer(self, fingerprint: &str, what: &str) -> String {
        let sender = match self {
            Self::Box => "Sent from a LosOS box.",
            Self::Desktop => "Sent from LosOS Desktop.",
            Self::Installer => "Sent by the LosOS installer.",
        };
        format!(
            "\n<sub>{sender} Fingerprint {fingerprint}: reports of the same {what} are added \
             here as comments.</sub>\n"
        )
    }
}

/// A report, as it is shown and as it is sent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub title: String,
    pub body: String,
    /// Eight hex digits, also at the end of the title.
    pub fingerprint: String,
}

impl Report {
    /// The body with the person's own words, when they wrote any, quoted
    /// first under `heading` (**From the person installing:**).
    #[must_use]
    pub fn with_note(&self, heading: &str, note: &str) -> String {
        let note = note.trim();
        if note.is_empty() {
            self.body.clone()
        } else {
            format!("**{heading}**\n\n{}\n\n{}", note.quoted(), self.body)
        }
    }
}
