//! What an install tells the person watching, as data.

use std::fmt;

use crate::{UnlockKind, Until};

/// A line for the console or a progress screen. The texts here are plain
/// defaults; a system with its own screen matches on the variant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Note {
    /// The disks about to be erased.
    Drives(Vec<String>),
    /// How the disk will be unlocked.
    Unlock(UnlockKind),
    /// Key-file unlock: the key is on the unencrypted boot partition. Said
    /// first and again just before [`Note::Done`], which is what stays on
    /// the screen.
    KeyOnBootPartition,
    /// The plan stopped early, as asked.
    Stopped(Until),
    /// The install finished.
    Done,
}

impl fmt::Display for Note {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Note::Drives(ds) => write!(f, "target drives: {}", ds.join(" ")),
            Note::Unlock(UnlockKind::Tpm) => {
                f.write_str("unlock: TPM2 (disk key sealed to the chip; recovery key kept inside the volume)")
            }
            Note::Unlock(UnlockKind::Clevis) => {
                f.write_str("unlock: TPM2 and Tang (Clevis); recovery key kept inside the volume")
            }
            Note::Unlock(UnlockKind::Keyfile) => f.write_str("unlock: key file in the initrd"),
            Note::KeyOnBootPartition => f.write_str(
                "warning: no TPM2, so the disk key is on the unencrypted boot partition and anyone with this disk can read it",
            ),
            Note::Stopped(Until::Formatted) => f.write_str("formatted and mounted; stopping, as asked"),
            Note::Stopped(Until::Mounted) => f.write_str("the target is mounted and ready; stopping, as asked"),
            Note::Stopped(Until::Installed) | Note::Done => {
                f.write_str("done. Remove the install medium and restart into the installed system.")
            }
        }
    }
}
