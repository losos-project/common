use crate::Check;

impl Check {
    /// A stable identifier, such as `SecureBoot`, for ids and keys.
    #[must_use]
    pub fn id(self) -> &'static str {
        match self {
            Check::SecureBoot => "SecureBoot",
            Check::Tpm20 => "Tpm20",
            Check::MeasuredBoot => "MeasuredBoot",
            Check::DiskEncryption => "DiskEncryption",
            Check::VerityUsr => "VerityUsr",
            Check::KernelLockdown => "KernelLockdown",
            Check::ModuleSigning => "ModuleSigning",
            Check::Iommu => "Iommu",
            Check::KptrRestrict => "KptrRestrict",
            Check::DmesgRestrict => "DmesgRestrict",
            Check::UnprivilegedBpf => "UnprivilegedBpf",
            Check::BpfJitHarden => "BpfJitHarden",
        }
    }

    /// One line naming the check, for a row title.
    #[must_use]
    pub fn summary(self) -> &'static str {
        match self {
            Check::SecureBoot => "Secure Boot",
            Check::Tpm20 => "TPM 2.0 device",
            Check::MeasuredBoot => "Measured boot",
            Check::DiskEncryption => "Disk encryption",
            Check::VerityUsr => "Verified system image",
            Check::KernelLockdown => "Kernel lockdown",
            Check::ModuleSigning => "Kernel module signatures",
            Check::Iommu => "Device memory protection",
            Check::KptrRestrict => "Kernel address exposure",
            Check::DmesgRestrict => "Kernel log access",
            Check::UnprivilegedBpf => "Unprivileged BPF",
            Check::BpfJitHarden => "BPF JIT hardening",
        }
    }
}
