//! The credential store: every secret a machine keeps, as systemd sees it.
//!
//! Each secret is one file in a store directory, such as
//! `/etc/credstore.encrypted`, encrypted by `systemd-creds` to the TPM, or
//! to the host key in `/var/lib/systemd/credential.secret` on a machine
//! without one, and handed to the services that read it with
//! `LoadCredentialEncrypted=`. The plaintext then exists only in that
//! service's credential directory, memory that systemd removes when the
//! service stops.
//!
//! The [`Registry`] is a JSON file the system renders from its own
//! declarations: the store, a runtime directory for the boot unit's notes,
//! the key and every [`Entry`]. It is the whole list: a name not in it is
//! not a credential, whatever files lie in the store. [`Credentials`] reads
//! it on every call, so a new credential needs no restart of the reader.
//!
//! A value never leaves through a [`Status`]. The writes are "make a new
//! one" ([`Credentials::rotate`]), "seal this" ([`Credentials::put`]),
//! "forget it" and "adopt the plaintext an older build kept"
//! ([`Credentials::adopt`]). Sealing goes through [`Seal`] and randomness
//! through [`Entropy`], so the bookkeeping is tested without a TPM.

mod adopt;
mod durable;
mod error;
mod fake;
mod format;
mod registry;
mod seal;
mod status;
mod store;
mod systemd;

pub use error::{Error, Refused};
pub use fake::{CountingEntropy, FakeSeal};
pub use format::{Format, Key, Limit};
pub use registry::{Entry, Note, Registry};
pub use seal::{Entropy, Seal};
pub use status::{Notes, Source, Status};
pub use store::Credentials;
pub use systemd::SystemdCreds;

#[cfg(test)]
mod tests;
