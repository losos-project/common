//! Long jobs as systemd-run transient units, and a watcher for each.
//!
//! A job that restarts the daemon that started it (`nixos-rebuild switch`
//! restarts the daemon that asked for it) cannot be a child process: it
//! would die with the daemon. A transient unit survives, and the new daemon
//! re-attaches a watcher to it ([`Watch::reattach`]).
//!
//! Do not start the unit with `--collect`: its `ExecMainStatus` has to stay
//! readable after it exits, which is how the exit code is recovered.
//!
//! [`Units`] is everything the watcher asks of systemd ([`Systemd`] is the
//! real one) and [`Record`] is where the outcome goes: the caller's own
//! state, under its own lock.

mod bound;
mod poll;
mod record;
mod systemd;
mod tail;
mod transient;
mod watch;

pub use bound::{LogBound, Patience};
pub use poll::Poll;
pub use record::{End, LaunchFailed, Record};
pub use systemd::{Systemd, Units};
pub use tail::Tail;
pub use transient::Transient;
pub use watch::Watch;
