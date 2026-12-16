//! Why a plan is refused before any disk is touched.

use std::fmt;

/// Options that cannot make an install. Every one is found while planning,
/// so nothing has been erased when it is reported.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// An explicit drive list that is empty.
    NoDrives,
    /// Detection found no whole, fixed, unmounted disk large enough.
    NoCandidates,
    /// A TPM2 was asked for and none is visible.
    NoChip,
    /// Clevis unlock with no Tang server.
    NoTang,
    /// A Tang address or thumbprint of the wrong shape, with the argument.
    BadTang(String),
    /// More than one Tang server marked as required on its own.
    SeveralRequired,
    /// A step needs the configuration (a disko or nixos-install from the
    /// flake) and the options name none.
    NoConfig,
    /// The per-machine file's path is relative and there is no
    /// configuration to put it in.
    RelativeTarget,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Refusal::NoDrives => "the drive list is empty",
            Refusal::NoCandidates => {
                "no candidate disk found (whole disks, not removable, large enough, nothing mounted); name the drives"
            }
            Refusal::NoChip => {
                "a TPM2 was asked for but none is visible (/dev/tpmrm0 or /dev/tpm0); enable it in the firmware or use the key file"
            }
            Refusal::NoTang => "Clevis unlock needs at least one Tang server",
            Refusal::BadTang(why) => why,
            Refusal::SeveralRequired => "only one Tang server can be required on its own",
            Refusal::NoConfig => "formatting or installing from the flake needs a configuration",
            Refusal::RelativeTarget => {
                "a relative per-machine file needs a configuration to be written into"
            }
        })
    }
}

impl std::error::Error for Refusal {}
