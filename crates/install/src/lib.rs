//! An unattended NixOS install onto every fixed disk, planned as data.
//!
//! This repartitions disks, so the shape keeps it honest:
//!
//! * which disks is [`Lsblk::candidates`], a pure function over
//!   `lsblk --json` output, tested with fixtures;
//! * the install is [`Options::plan`], a [`Plan`] of [`Step`]s, and a
//!   thin [`Plan::execute`] that walks it through the [`Install`] trait. Tests
//!   assert on the plan, so an ordering bug shows without formatting
//!   anything. [`Machine`] is the real [`Install`] over a [`Runner`] the
//!   caller gives, which runs each command its own way (a pseudo-terminal,
//!   a log, a progress screen).
//!
//! The load-bearing details, each kept here and tested:
//!
//! * the key file is 2048 random bytes spelled as 4096 hex characters with
//!   no newline ([`Keyfile`]): disko hands it to `cryptsetup` through a
//!   shell command substitution that drops NUL bytes and trailing
//!   newlines, while the initrd and `systemd-cryptenroll` read it raw, so
//!   raw bytes format the volume with one key and open it with another;
//! * the TPM2 token is sealed with `--tpm2-pcrs=` (no PCRs) right after
//!   formatting and before the long copy, so a chip that cannot seal fails
//!   in seconds, and an unattended firmware or kernel update never locks
//!   the owner out ([`Unlock`]);
//! * the key file is copied into the installed root's `/etc/keys` only
//!   when the initrd carries it (key-file unlock), because on the TPM2
//!   path that copy is what would put the key on the unencrypted ESP;
//! * the persistent volume's `nix` is bind-mounted over the target's
//!   `/nix` before installing, or the store lands on the tmpfs root;
//! * a cloned configuration loses its `.git`, because Nix exposes only
//!   tracked files to a flake and the per-machine file written into the
//!   clone afterwards would be invisible.
//!
//! Nothing here names a system's paths, options or files: the caller
//! passes them in [`Options`] and [`Paths`], and renders its own
//! per-machine file ([`Target`]).

mod block;
mod error;
mod install;
mod keyfile;
mod machine;
mod note;
mod options;
mod paths;
mod plan;
mod refusal;
mod runner;
mod source;
mod step;
mod tang;
mod unlock;

pub use block::{BlockDev, Drives, Lsblk, Mountpoints, Removable};
pub use error::Error;
pub use install::Install;
pub use keyfile::Keyfile;
pub use machine::{Activity, Machine, Runner};
pub use note::Note;
pub use options::{Options, Target, Until};
pub use paths::Paths;
pub use refusal::Refusal;
pub use runner::Committer;
pub use source::{Config, Format, System};
pub use step::{Plan, Step};
pub use tang::{ClevisPolicy, Tang};
pub use unlock::{Unlock, UnlockKind};
