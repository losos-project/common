//! System administration without root.
//!
//! An administrator never becomes root to change the system. They ask a
//! daemon on the system bus that runs as an account of its own, and the daemon
//! asks polkit whether this caller may. polkit has an administrator
//! authenticate as themselves, and only then does the daemon act, through
//! systemd. It starts, stops, restarts and reloads units, and updates the
//! system by starting `systemd-sysupdate.service`. It runs no command of the
//! caller's and opens no shell.
//!
//! Both systems that share this repository use it. What is installed is the same on
//! each: the D-Bus policy, the polkit actions and a unit, which
//! `modules/system-control` sets up. Only the update unit differs, and it is
//! an option there.

mod client;
mod daemon;
mod endpoint;
mod failure;
mod proxies;
mod unit;

pub use client::{Client, Terminal};
pub use daemon::{Daemon, UpdateUnits};
pub use endpoint::{Action, Endpoint};
pub use failure::Failure;
pub use unit::{Unit, Verb};
