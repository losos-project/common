use crate::Check;

impl Check {
    /// A paragraph saying what the protection buys, for a reader.
    #[must_use]
    pub fn description(self) -> &'static str {
        match self {
            Check::SecureBoot => {
                "The firmware refused to run any boot code that was not signed \
                 by a key it trusts."
            }
            Check::Tpm20 => {
                "A TPM 2.0 lets the system seal disk encryption keys to the \
                 exact software that booted, so a disk removed from this \
                 machine cannot be unlocked elsewhere."
            }
            Check::MeasuredBoot => {
                "Each stage of the boot recorded a measurement of the next into \
                 the TPM, so it is possible to tell whether the system that \
                 booted is the system that was expected."
            }
            Check::DiskEncryption => {
                "Personal files are stored on an encrypted volume, so removing \
                 the drive does not reveal them."
            }
            Check::VerityUsr => {
                "The operating system's files are checked against a signed hash \
                 tree every time they are read, so a modified system file \
                 cannot go unnoticed."
            }
            Check::KernelLockdown => {
                "Even an administrator cannot read or modify the running \
                 kernel's memory, which keeps a compromised account from \
                 becoming a compromised kernel."
            }
            Check::ModuleSigning => {
                "The kernel loads only modules signed by a trusted key, so a \
                 driver cannot be replaced without that key."
            }
            Check::Iommu => {
                "Plugged-in devices are prevented from reading memory that does \
                 not belong to them, the defence against a malicious peripheral."
            }
            Check::KptrRestrict => {
                "Kernel memory addresses are hidden from unprivileged programs, \
                 which removes the easiest way to defeat address randomisation."
            }
            Check::DmesgRestrict => {
                "The kernel log is readable only by administrators. It routinely \
                 contains memory addresses and hardware details."
            }
            Check::UnprivilegedBpf => {
                "Ordinary users cannot load BPF programs into the kernel. BPF is \
                 powerful by design and a recurring source of privilege \
                 escalation."
            }
            Check::BpfJitHarden => {
                "Kernel-generated machine code is hardened against being used as \
                 an attack primitive."
            }
        }
    }
}
