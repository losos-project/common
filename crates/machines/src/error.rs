//! Why a question about the machines has no answer.

use core::fmt;
use std::io;

/// A `Result` that fails with this crate's [`Error`].
pub type Result<T, E = Error> = core::result::Result<T, E>;

/// Why a question about the machines has no answer. A service that asked who
/// is calling refuses the caller on any of them.
#[derive(Debug)]
pub enum Error {
    /// libvirt did not answer, or refused.
    Libvirt(losos_libvirt::Error),
    /// The keeper did not do it, or refused.
    Keeper(String),
    /// The records of the machines with a unit of their own are not readable.
    Records(io::Error),
    /// A machine's definition is not one.
    Definition(String),
    /// Two running machines claim this vsock address.
    Ambiguous(u32),
    /// No machine has this name.
    NoMachine(String),
    /// The machine does not run, or its guest agent has not answered.
    Silent(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Libvirt(error) => write!(f, "libvirt: {error}"),
            Error::Keeper(why) | Error::Silent(why) => write!(f, "{why}"),
            Error::Records(error) => write!(f, "cannot read the machines' records: {error}"),
            Error::Definition(why) => write!(f, "a machine's definition is not readable: {why}"),
            Error::Ambiguous(cid) => write!(f, "two machines claim the address {cid}"),
            Error::NoMachine(name) => write!(f, "there is no machine called {name}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Libvirt(error) => Some(error),
            Error::Records(error) => Some(error),
            _ => None,
        }
    }
}

impl From<losos_libvirt::Error> for Error {
    fn from(error: losos_libvirt::Error) -> Error {
        Error::Libvirt(error)
    }
}

impl From<zbus::Error> for Error {
    fn from(error: zbus::Error) -> Error {
        match error {
            // What the keeper says is for a person to read, and what D-Bus
            // calls it is not.
            zbus::Error::MethodError(name, Some(why), _) if name.ends_with(".Silent") => {
                Error::Silent(why)
            }
            zbus::Error::MethodError(_, Some(why), _) => Error::Keeper(why),
            error => Error::Keeper(format!("the machines' keeper cannot be asked: {error}")),
        }
    }
}
