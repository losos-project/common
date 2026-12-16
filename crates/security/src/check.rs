use crate::firmware::Firmware;
use crate::kernel::Kernel;
use crate::storage::Storage;
use crate::sysctl::Sysctl;
use crate::{Level, Observation, Root};

/// One of the twelve checks, in the order they are shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Check {
    SecureBoot,
    Tpm20,
    MeasuredBoot,
    DiskEncryption,
    VerityUsr,
    KernelLockdown,
    ModuleSigning,
    Iommu,
    KptrRestrict,
    DmesgRestrict,
    UnprivilegedBpf,
    BpfJitHarden,
}

impl Check {
    /// Every check, in the order they are shown.
    #[must_use]
    pub fn all() -> [Check; 12] {
        [
            Check::SecureBoot,
            Check::Tpm20,
            Check::MeasuredBoot,
            Check::DiskEncryption,
            Check::VerityUsr,
            Check::KernelLockdown,
            Check::ModuleSigning,
            Check::Iommu,
            Check::KptrRestrict,
            Check::DmesgRestrict,
            Check::UnprivilegedBpf,
            Check::BpfJitHarden,
        ]
    }

    /// The level this check contributes to.
    #[must_use]
    pub fn level(self) -> Level {
        match self {
            Check::SecureBoot | Check::Tpm20 | Check::DiskEncryption => Level::One,
            Check::MeasuredBoot | Check::Iommu | Check::KptrRestrict | Check::DmesgRestrict => {
                Level::Two
            }
            Check::VerityUsr
            | Check::KernelLockdown
            | Check::ModuleSigning
            | Check::UnprivilegedBpf
            | Check::BpfJitHarden => Level::Three,
        }
    }

    /// Run the check against a root, reading only what it needs.
    #[must_use]
    pub fn observe(self, root: &Root) -> Observation {
        match self {
            Check::SecureBoot => Firmware::new(root).secure_boot(),
            Check::Tpm20 => Firmware::new(root).tpm20(),
            Check::MeasuredBoot => Firmware::new(root).measured_boot(),
            Check::DiskEncryption => Storage::new(root).disk_encryption(),
            Check::VerityUsr => Storage::new(root).verity_usr(),
            Check::KernelLockdown => Kernel::new(root).lockdown(),
            Check::ModuleSigning => Kernel::new(root).module_signing(),
            Check::Iommu => Kernel::new(root).iommu(),
            Check::KptrRestrict => Sysctl::new(root).at_least("kernel.kptr_restrict", 1),
            Check::DmesgRestrict => Sysctl::new(root).at_least("kernel.dmesg_restrict", 1),
            Check::UnprivilegedBpf => {
                Sysctl::new(root).at_least("kernel.unprivileged_bpf_disabled", 1)
            }
            Check::BpfJitHarden => Sysctl::new(root).at_least("net.core.bpf_jit_harden", 1),
        }
    }
}
