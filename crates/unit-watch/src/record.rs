//! Where a job's outcome goes: the caller's own state.

use std::fmt;

/// How a watched unit ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    /// It exited with this code.
    Exited(i32),
    /// It could not be read for [`crate::Patience::UnknownPolls`] polls in
    /// a row: a reboot or a manual stop, and the outcome is unknown.
    Vanished,
}

/// The caller's record of jobs. Each method is called once per outcome.
pub trait Record: Send + 'static {
    /// `job` ended. Called on the watcher's thread, which holds no lock of
    /// the caller's: take it here. Drop the outcome if a newer job has
    /// replaced `job`, or a slow watcher overwrites the newer one's.
    fn finished(&self, job: &str, end: End);

    /// `job`'s unit did not start. Called on the thread that asked for the
    /// start, which may already hold the caller's lock: do not take it again.
    fn launch_failed(&self, job: &str, detail: &str);

    /// The job the record says is still running, if any, for a watcher to
    /// re-attach to after a restart.
    fn in_flight(&self) -> Option<String>;
}

/// A unit that did not start, with the detail a page shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaunchFailed(pub String);

impl fmt::Display for LaunchFailed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for LaunchFailed {}
