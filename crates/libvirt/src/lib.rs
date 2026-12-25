//! The calls `LosOS` makes of libvirt, in libvirt's own RPC protocol.
//!
//! XDR over the daemon's unix socket: nothing links `libvirt.so`. The
//! framing ([`wire`]) and XDR ([`xdr`]) do no I/O; [`Connection`] is the
//! blocking client. Numbers are those of `remote_protocol.x`.

mod calls;
mod connection;
mod define;
mod devices;
mod domain;
mod error;
mod storage;
mod transient;
mod upload;
pub mod wire;
pub mod xdr;

pub use connection::{Connection, Uri};
pub use define::Undefine;
pub use devices::{AddressSource, Affect};
pub use domain::Domain;
pub use error::{Error, ErrorCode, Result};
pub use storage::{Pool, Volume};
pub use transient::StartFlag;
pub use upload::Sparse;
pub use wire::{AuthType, Header, Kind, Limit, Procedure, Program, Status};
pub use xdr::{Decoder, Encoder};

#[cfg(test)]
mod tests;
