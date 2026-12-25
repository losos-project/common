//! The virtual machines on this computer, whatever runs them.
//!
//! [`Machines`] says which machine is at a vsock address, the way a host
//! service knows who is calling, and starts and stops them. libvirt runs
//! most; a machine with a systemd unit of its own leaves a [`Record`].

mod error;
mod host;
mod machine;
mod record;

pub use error::{Error, Result};
pub use host::Machines;
pub use machine::{Machine, Namespace};
pub use record::Record;

#[cfg(test)]
mod tests;
