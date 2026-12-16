//! How the installed system opens its persistent volume.

use crate::{ClevisPolicy, Refusal, Tang};

/// The way the disk key is kept. Every way formats the volume the same way,
/// unattended, from the random key file; they differ in what is added after.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unlock {
    /// The key file rides in the initrd on the unencrypted boot partition.
    /// Anyone with the disk can read it: the way for a machine with no TPM2.
    Keyfile,
    /// A LUKS2 token sealed to the TPM2 with no PCRs, by
    /// `systemd-cryptenroll`. The key file stays only inside the volume.
    Tpm,
    /// The key file sealed by Clevis to the TPM2 and Tang servers into a JWE
    /// the initrd carries. No systemd TPM2 token is enrolled.
    Clevis(Vec<Tang>),
}

/// The three ways, without their servers, for notes and screens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnlockKind {
    /// [`Unlock::Keyfile`].
    Keyfile,
    /// [`Unlock::Tpm`].
    Tpm,
    /// [`Unlock::Clevis`].
    Clevis,
}

impl Unlock {
    /// TPM2 or key file from an explicit choice and whether a chip is
    /// visible. No choice takes the chip where there is one. Asking for the
    /// chip where there is none is refused rather than quietly installing
    /// with the key on the boot partition.
    ///
    /// # Errors
    /// [`Refusal::NoChip`].
    pub fn resolve(explicit: Option<bool>, chip: bool) -> Result<Unlock, Refusal> {
        match explicit {
            Some(true) if !chip => Err(Refusal::NoChip),
            Some(true) => Ok(Unlock::Tpm),
            None if chip => Ok(Unlock::Tpm),
            Some(false) | None => Ok(Unlock::Keyfile),
        }
    }

    /// Which way, without the servers.
    #[must_use]
    pub fn kind(&self) -> UnlockKind {
        match self {
            Unlock::Keyfile => UnlockKind::Keyfile,
            Unlock::Tpm => UnlockKind::Tpm,
            Unlock::Clevis(_) => UnlockKind::Clevis,
        }
    }

    /// Whether the initrd carries a key (the key file or the JWE), so the
    /// installed root's `/etc/keys` needs its copy for the bootloader install.
    #[must_use]
    pub fn initrd_carries_key(&self) -> bool {
        !matches!(self, Unlock::Tpm)
    }

    /// Check the servers and make the policy, for Clevis.
    ///
    /// # Errors
    /// [`Refusal::NoTang`] or [`Refusal::SeveralRequired`].
    pub fn policy(&self) -> Result<Option<ClevisPolicy>, Refusal> {
        let Unlock::Clevis(servers) = self else {
            return Ok(None);
        };
        if servers.is_empty() {
            return Err(Refusal::NoTang);
        }
        if servers.iter().filter(|t| t.required).count() > 1 {
            return Err(Refusal::SeveralRequired);
        }
        Ok(Some(ClevisPolicy::new(servers)))
    }
}
