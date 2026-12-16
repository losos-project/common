//! What can go wrong, and what the store refuses.

use std::fmt;
use std::io;
use std::path::PathBuf;

/// A failure reading the registry or reaching the seal.
#[derive(Debug)]
pub enum Error {
    /// The registry file could not be read.
    Read(PathBuf, io::Error),
    /// The registry file is not the registry's JSON.
    Parse(PathBuf, serde_json::Error),
    /// There is no registry, so no store.
    NoStore,
    /// The name is not a credential in the registry.
    Unknown(String),
    /// An RSA key, which only the boot unit makes.
    BootOnly,
    /// Sealing, opening, restarting or the random source failed.
    Io(String, io::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Read(path, e) => write!(f, "reading {}: {e}", path.display()),
            Error::Parse(path, e) => write!(f, "reading {}: {e}", path.display()),
            Error::NoStore => f.write_str("this build has no credential store"),
            Error::Unknown(name) => write!(f, "{name} is not a credential of this box"),
            Error::BootOnly => f.write_str("an RSA key is made at boot only"),
            Error::Io(what, e) => write!(f, "{what}: {e}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Read(_, e) | Error::Io(_, e) => Some(e),
            Error::Parse(_, e) => Some(e),
            Error::NoStore | Error::Unknown(_) | Error::BootOnly => None,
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

/// A request the store refuses, in words a page shows as they are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refused {
    /// No credential by that name.
    NotFound,
    /// The value is a person's to give, or one the boot unit alone makes.
    NotRotatable,
    /// Larger than [`crate::Limit::Value`].
    TooLarge,
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Refused::NotFound => "this box has no credential by that name",
            Refused::NotRotatable => "this credential cannot be replaced from here",
            Refused::TooLarge => "the value is larger than a credential takes",
        })
    }
}

impl std::error::Error for Refused {}
