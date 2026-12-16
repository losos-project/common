//! What a credential is sealed to, the shapes of value a machine makes, and
//! the size bound.

use std::fmt::Write as _;

use base64::Engine as _;
use serde::{Deserialize, Serialize};

use crate::{Entropy, Error};

/// What a credential is sealed to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Key {
    /// The machine's TPM, bound to no PCRs.
    Tpm2,
    /// `/var/lib/systemd/credential.secret`, root only, without a TPM.
    Host,
}

impl Key {
    /// What `systemd-creds encrypt --with-key=` takes.
    #[must_use]
    pub fn as_arg(self) -> &'static str {
        match self {
            Key::Tpm2 => "tpm2",
            Key::Host => "host",
        }
    }

    /// The key a note in the runtime directory names, if it names one.
    #[must_use]
    pub fn from_note(text: &str) -> Option<Key> {
        match text.trim() {
            "tpm2" => Some(Key::Tpm2),
            "host" => Some(Key::Host),
            _ => None,
        }
    }
}

/// How a machine makes a value of its own; a new value must have the shape
/// the service expects, the same one the boot unit makes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Format {
    /// 32 random bytes as 64 lowercase hex characters.
    #[serde(rename = "hex-32")]
    Hex32,
    /// 64 random bytes as 128 lowercase hex characters.
    #[serde(rename = "hex-64")]
    Hex64,
    /// 24 random bytes in standard base64.
    #[serde(rename = "base64-24")]
    Base64of24,
    /// An RSA private key in PEM, which only the boot unit makes.
    #[serde(rename = "rsa-2048")]
    Rsa2048,
}

impl Format {
    /// A new value of this shape, from `entropy`.
    ///
    /// # Errors
    /// [`Error::BootOnly`] for an RSA key, [`Error::Io`] when the random
    /// source fails.
    pub fn make(self, entropy: &dyn Entropy) -> Result<Vec<u8>, Error> {
        let random = |n: usize| -> Result<Vec<u8>, Error> {
            let mut bytes = vec![0; n];
            entropy
                .fill(&mut bytes)
                .map_err(Error::io("the system random source failed"))?;
            Ok(bytes)
        };
        let text = match self {
            Format::Hex32 => Format::hex(&random(32)?),
            Format::Hex64 => Format::hex(&random(64)?),
            Format::Base64of24 => base64::engine::general_purpose::STANDARD.encode(random(24)?),
            Format::Rsa2048 => return Err(Error::BootOnly),
        };
        Ok(text.into_bytes())
    }

    /// Lowercase hex.
    fn hex(bytes: &[u8]) -> String {
        bytes.iter().fold(String::new(), |mut text, b| {
            let _ = write!(text, "{b:02x}");
            text
        })
    }
}

/// Bounds on what the store takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum Limit {
    /// The largest value a credential takes. systemd's own limit is 1 MiB;
    /// a bucket's settings are a few hundred bytes.
    Value = 64 * 1024,
}

impl Limit {
    /// The bound in bytes.
    #[must_use]
    pub fn bytes(self) -> usize {
        self as usize
    }
}
