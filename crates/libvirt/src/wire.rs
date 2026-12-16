//! The protocol's numbers and message framing, with no I/O: a message is
//! its length, a six-word header and an XDR body ([`crate::xdr`]).

mod header;
mod limits;
mod program;

pub use header::{Header, Kind, Status};
pub use limits::{AuthType, Limit};
pub use program::{Procedure, Program};
