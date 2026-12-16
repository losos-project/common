//! The ordered steps of a grow, and the argv each becomes.

use std::fmt;

use crate::{VgFree, Volume};

/// One step of an online grow. Data rather than a call, so the order is
/// testable without a disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GrowAction {
    /// `lvextend -l +<extents> /dev/<group>/<logical>`
    ExtendLv {
        /// Extents to add, every free one.
        extents: u64,
    },
    /// `cryptsetup resize <mapping> [--key-file <path>]`. Without a key
    /// file and with no volume key in the kernel keyring, cryptsetup
    /// prompts on stdin, which a daemon has not got: it fails with
    /// "Nothing to read on input." after lvextend already ran.
    ResizeLuks {
        /// A key file that opens the volume, if there is one.
        key_file: Option<String>,
    },
    /// `resize2fs <filesystem device>`, growing to fill it.
    ResizeFs,
}

/// The volume group has no free extents, so there is nothing to grow into.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoFreeExtents {
    /// The volume group that is full.
    pub group: String,
}

impl fmt::Display for NoFreeExtents {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} has no free extents; nothing to grow into. Add a disk \
             (pvcreate + vgextend), or leave part of the volume group \
             unallocated at install time.",
            self.group
        )
    }
}

impl std::error::Error for NoFreeExtents {}

impl GrowAction {
    /// The steps that grow `volume` into `free`, in order. The LUKS step is
    /// there only when the volume has a mapping. No free extents is an
    /// error, not an empty plan: a grow that quietly does nothing is the
    /// failure this exists to avoid.
    ///
    /// # Errors
    /// [`NoFreeExtents`] when the volume group has none.
    pub fn plan(
        volume: &Volume,
        free: VgFree,
        key_file: Option<&str>,
    ) -> Result<Vec<GrowAction>, NoFreeExtents> {
        if free.free_extents == 0 {
            return Err(NoFreeExtents {
                group: volume.group.clone(),
            });
        }
        let mut plan = vec![GrowAction::ExtendLv {
            extents: free.free_extents,
        }];
        if volume.mapping.is_some() {
            plan.push(GrowAction::ResizeLuks {
                key_file: key_file.map(str::to_string),
            });
        }
        plan.push(GrowAction::ResizeFs);
        Ok(plan)
    }

    /// The command line this step runs on `volume`.
    #[must_use]
    pub fn argv(&self, volume: &Volume) -> Vec<String> {
        match self {
            // `+`: without it lvextend reads an absolute extent count and
            // shrinks a volume that already has more.
            GrowAction::ExtendLv { extents } => vec![
                "lvextend".into(),
                "-l".into(),
                format!("+{extents}"),
                volume.logical_path(),
            ],
            GrowAction::ResizeLuks { key_file } => {
                let mapping = volume.mapping.clone().unwrap_or_default();
                let mut argv = vec!["cryptsetup".into(), "resize".into(), mapping];
                if let Some(path) = key_file {
                    argv.push("--key-file".into());
                    argv.push(path.clone());
                }
                argv
            }
            // No size argument: resize2fs grows to fill the device it is
            // given, which is what makes the order load-bearing.
            GrowAction::ResizeFs => vec!["resize2fs".into(), volume.filesystem_path()],
        }
    }
}
