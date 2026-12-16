//! What can go wrong while an install runs.

use std::fmt;
use std::io;

/// A step that failed. The install stops at the first one.
#[derive(Debug)]
pub enum Error {
    /// A file operation, said with what was being done.
    Io(String, io::Error),
    /// A command that could not start or exited unsuccessfully: its command
    /// line and why.
    Command(String, String),
    /// A step of the caller's own ([`crate::Step::Custom`]).
    Custom(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(what, e) => write!(f, "{what}: {e}"),
            Error::Command(line, why) => write!(f, "{line} failed: {why}"),
            Error::Custom(why) => f.write_str(why),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Io(_, e) => Some(e),
            Error::Command(..) | Error::Custom(_) => None,
        }
    }
}

impl Error {
    /// An I/O failure, said with what was being done.
    pub(crate) fn io(what: impl Into<String>) -> impl FnOnce(io::Error) -> Error {
        let what = what.into();
        move |e| Error::Io(what, e)
    }
}
