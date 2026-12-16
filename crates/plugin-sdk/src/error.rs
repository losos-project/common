//! Why a host call did not do what was asked.

use crate::wit::types as w;

/// `wit/types.wit`'s `error`.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    /// Outside what the manifest grants.
    #[error("denied: {0}")]
    Denied(String),
    /// The file, unit, lock or key is not there.
    #[error("not found")]
    NotFound,
    /// Tried and failed; the words are for the journal.
    #[error("{0}")]
    Failed(String),
    /// A deadline passed first.
    #[error("timed out")]
    TimedOut,
}

impl Error {
    #[must_use]
    pub fn is_not_found(&self) -> bool {
        matches!(self, Error::NotFound)
    }
}

impl From<w::Error> for Error {
    fn from(e: w::Error) -> Self {
        match e {
            w::Error::Denied(why) => Error::Denied(why),
            w::Error::NotFound => Error::NotFound,
            w::Error::Failed(why) => Error::Failed(why),
            w::Error::TimedOut => Error::TimedOut,
        }
    }
}

/// A host call's outcome.
pub type Result<T> = std::result::Result<T, Error>;
