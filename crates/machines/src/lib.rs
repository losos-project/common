//! The virtual machines on this computer, whatever runs them.
//!
//! [`Machines`] says which machine is at a vsock address, the way a host
//! service knows who is calling, and starts and stops them. A machine with a
//! systemd unit of its own leaves a [`Record`] while it runs. `LosOS` Desktop
//! has a [`Keeper`] for the machines people make, whose definitions are
//! [`Kept`] in files; libvirt has them on a computer without one.

mod error;
mod host;
mod keeper;
mod kept;
mod machine;
mod record;

pub use error::{Error, Result};
pub use host::Machines;
pub use keeper::Keeper;
pub use kept::Kept;
pub use machine::{Machine, Namespace};
pub use record::Record;

#[cfg(test)]
mod tests;
