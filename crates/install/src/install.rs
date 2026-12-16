//! The effects an install needs, one method per [`crate::Step`].

use std::path::Path;

use crate::{ClevisPolicy, Config, Error, Format, Note, System};

/// The effects the plan is walked through. There is no method that lists
/// the disks: that is an input to the planner, not something a fake should
/// have to simulate. [`crate::Machine`] is the real one.
pub trait Install<X> {
    /// Show a note.
    fn note(&mut self, note: &Note);
    /// Make the key file unless it exists.
    ///
    /// # Errors
    /// When it cannot be made.
    fn ensure_keyfile(&mut self, path: &Path) -> Result<(), Error>;
    /// Put the configuration in `work`, without `.git`.
    ///
    /// # Errors
    /// When it cannot be fetched.
    fn fetch_config(&mut self, config: &Config, work: &Path) -> Result<(), Error>;
    /// Write a file whole.
    ///
    /// # Errors
    /// When it cannot be written.
    fn write_file(&mut self, path: &Path, text: &str) -> Result<(), Error>;
    /// Partition, format and mount.
    ///
    /// # Errors
    /// When disko fails.
    fn format(&mut self, format: &Format, work: &Path) -> Result<(), Error>;
    /// Seal a TPM2 token on `device`, opening it with `keyfile`.
    ///
    /// # Errors
    /// When the chip cannot seal.
    fn enroll_tpm(&mut self, device: &Path, keyfile: &Path) -> Result<(), Error>;
    /// Seal `keyfile` into `jwe` under `policy`.
    ///
    /// # Errors
    /// When a server cannot be reached or the chip cannot seal.
    fn seal_clevis(
        &mut self,
        keyfile: &Path,
        jwe: &Path,
        policy: &ClevisPolicy,
    ) -> Result<(), Error>;
    /// Bind `src` onto `dst`.
    ///
    /// # Errors
    /// When the mount fails.
    fn bind_mount(&mut self, src: &Path, dst: &Path) -> Result<(), Error>;
    /// Copy a secret.
    ///
    /// # Errors
    /// When the copy fails.
    fn copy_secret(&mut self, src: &Path, dst: &Path) -> Result<(), Error>;
    /// Install the system into `mount`.
    ///
    /// # Errors
    /// When nixos-install fails.
    fn install(&mut self, system: &System, work: &Path, mount: &Path) -> Result<(), Error>;
    /// Lay `work` at `dest` as a git repository with one commit.
    ///
    /// # Errors
    /// When the copy or git fails.
    fn lay_config(&mut self, work: &Path, dest: &Path) -> Result<(), Error>;
    /// The caller's own step.
    ///
    /// # Errors
    /// Whatever the caller's step reports.
    fn custom(&mut self, step: &X) -> Result<(), Error>;
}
