//! Who may read the logs: the caller's own sign-in, behind a trait.

use crate::http::Request;

/// What a request's sender may do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    /// An administrator: they read the logs.
    Admin,
    /// Signed in, but not an administrator.
    Refused,
    /// Not signed in.
    Nobody,
}

/// The system's sign-in. `LosOS` checks its spare key and the groups its
/// sign-in service names; another system checks its own.
pub trait Gate {
    /// Who sent `req`.
    fn access(&self, req: &Request) -> Access;

    /// Values hidden from every line wherever they appear, read on every
    /// request (a spare key that may change).
    fn secrets(&self) -> Vec<String>;
}
