use crate::{Finding, Observation, Root};

/// The checks that read what the firmware and the TPM report.
pub(crate) struct Firmware<'a> {
    root: &'a Root,
}

impl<'a> Firmware<'a> {
    pub(crate) fn new(root: &'a Root) -> Self {
        Self { root }
    }

    /// UEFI Secure Boot, read from the efivar and not from a bootloader.
    ///
    /// The first four bytes are EFI attributes and the fifth is the value.
    /// It is binary: with Secure Boot off the byte is 0x00, not the
    /// character `0`, so reading it as text would be wrong.
    pub(crate) fn secure_boot(&self) -> Observation {
        let var = "/sys/firmware/efi/efivars/SecureBoot-8be4df61-93ca-11d2-aa0d-00e098032b8c";
        let raw = self.root.read_bytes(var);
        let Some(bytes) = raw else {
            return Observation::new(
                Finding::Absent,
                format!("{var}: absent (not booted via UEFI?)"),
            );
        };
        match bytes.get(4) {
            Some(1) => Observation::new(Finding::Met, format!("{var}: byte 4 = 1")),
            Some(other) => Observation::new(Finding::NotMet, format!("{var}: byte 4 = {other}")),
            None => Observation::new(Finding::Unknown, format!("{var}: shorter than 5 bytes")),
        }
    }

    /// A TPM 2.0 has to exist before anything can be sealed to it.
    ///
    /// A 1.2 TPM is unsupported, not a pass: it cannot do the PCR policies
    /// systemd-cryptenroll binds a key with.
    pub(crate) fn tpm20(&self) -> Observation {
        let path = "/sys/class/tpm/tpm0/tpm_version_major";
        match self.root.read(path).as_deref() {
            Some("2") => Observation::new(Finding::Met, format!("{path}: 2")),
            Some(other) => Observation::new(
                Finding::Unsupported,
                format!("{path}: {other} (2.0 required)"),
            ),
            None => Observation::new(Finding::Absent, "/sys/class/tpm/tpm0: absent".to_string()),
        }
    }

    /// Measured boot: the boot chain recorded itself into the PCRs.
    ///
    /// The event log's existence is the signal. Without it the PCR values
    /// exist but nothing says what produced them.
    pub(crate) fn measured_boot(&self) -> Observation {
        let log = "/sys/kernel/security/tpm0/binary_bios_measurements";
        if self.root.exists(log) {
            Observation::new(Finding::Met, format!("{log}: present"))
        } else {
            Observation::new(Finding::NotMet, format!("{log}: absent"))
        }
    }
}
