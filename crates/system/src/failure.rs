//! What went wrong, in words a person can act on.

use std::fmt;

/// An error with its explanation and, when there is one, what to do about it.
#[derive(Debug)]
pub struct Failure {
    message: String,
    help: Option<&'static str>,
}

impl Failure {
    /// A failure with nothing to add to its message.
    #[must_use]
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            help: None,
        }
    }

    /// The same failure with advice for the person reading it.
    #[must_use]
    pub fn with_help(mut self, help: &'static str) -> Self {
        self.help = Some(help);
        self
    }

    /// The advice, if there is any.
    #[must_use]
    pub const fn help(&self) -> Option<&'static str> {
        self.help
    }
}

impl From<zbus::Error> for Failure {
    fn from(error: zbus::Error) -> Self {
        Self::new(error.to_string())
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for Failure {}
