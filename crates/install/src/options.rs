//! Everything the planner needs, all of it the caller's.

use std::path::PathBuf;

use crate::{Config, Drives, Format, Paths, System, Unlock};

/// The per-machine file the system renders itself, such as
/// `modules/install-target.nix`: drives, firmware and unlock mode in the
/// system's own option names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    /// Relative: inside the configuration's work directory, before disko
    /// reads it. Absolute: written there as it is.
    pub path: PathBuf,
    /// The file's text.
    pub text: String,
}

/// How far the install goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Until {
    /// Format, mount and enrol, then stop: a test of the layout.
    Formatted,
    /// Also bind the store, so the target is ready for a manual install.
    Mounted,
    /// The whole install.
    Installed,
}

/// The options of one install. `X` is a step of the caller's own, run at
/// the two places the caller can add to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options<X> {
    /// Which disks.
    pub drives: Drives,
    /// How the volume is unlocked.
    pub unlock: Unlock,
    /// Where everything goes.
    pub paths: Paths,
    /// Where the configuration comes from, if from anywhere.
    pub config: Option<Config>,
    /// The configuration's work directory on the medium.
    pub work: PathBuf,
    /// The per-machine file.
    pub target: Option<Target>,
    /// How the disks are formatted.
    pub format: Format,
    /// What is installed.
    pub system: System,
    /// How far to go.
    pub until: Until,
    /// More staged secrets copied into the volume's keys directory under
    /// their own names, such as the claim on a Tang server of one's own.
    pub persist_secrets: Vec<PathBuf>,
    /// The caller's steps after the configuration and per-machine file are
    /// in place and before anything is formatted.
    pub before_format: Vec<X>,
    /// The caller's steps after the system and its configuration are on
    /// the disk.
    pub after_install: Vec<X>,
}
