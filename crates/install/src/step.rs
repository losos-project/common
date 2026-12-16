//! One side effect of an install, as data, and the plan that orders them.

use std::path::PathBuf;

use crate::{ClevisPolicy, Config, Error, Format, Install, Note, System};

/// One step. Keeping these as data rather than calling into the world is
/// what makes the order testable. `X` is a step of the caller's own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step<X> {
    /// Tell the person watching.
    Note(Note),
    /// Make the random key file unless it exists.
    EnsureKeyfile(PathBuf),
    /// Put the configuration in the work directory, without its `.git`.
    FetchConfig(Config, PathBuf),
    /// Write a file whole: the per-machine file.
    WriteFile(PathBuf, String),
    /// Partition, format and mount; the work directory for a flake.
    Format(Format, PathBuf),
    /// Seal a LUKS2 token to the TPM2 on the device (first), opening it with
    /// the key file (second). Never prompts.
    EnrollTpm(PathBuf, PathBuf),
    /// Seal the key file (first) into a JWE (second) under the policy.
    SealClevis(PathBuf, PathBuf, ClevisPolicy),
    /// Bind-mount the first path onto the second, making both.
    BindMount(PathBuf, PathBuf),
    /// Copy a secret, 0600 in a 0700 directory.
    CopySecret(PathBuf, PathBuf),
    /// Install the system: what, the work directory, the target root.
    Install(System, PathBuf, PathBuf),
    /// Lay the work directory at the destination as a git repository.
    LayConfig(PathBuf, PathBuf),
    /// The caller's own step.
    Custom(X),
}

/// The ordered steps of one install.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan<X>(pub Vec<Step<X>>);

impl<X> Plan<X> {
    /// Walk the steps through `install`, stopping at the first failure.
    ///
    /// # Errors
    /// The failing step's [`Error`].
    pub fn execute(&self, install: &mut impl Install<X>) -> Result<(), Error> {
        self.0.iter().try_for_each(|step| step.run(install))
    }

    /// Where the first step matching `pred` is, for tests and callers that
    /// check an order.
    #[must_use]
    pub fn position(&self, pred: impl Fn(&Step<X>) -> bool) -> Option<usize> {
        self.0.iter().position(pred)
    }
}

impl<X> Step<X> {
    /// Run this one step.
    ///
    /// # Errors
    /// What the [`Install`] method returned.
    pub fn run(&self, i: &mut impl Install<X>) -> Result<(), Error> {
        match self {
            Step::Note(n) => {
                i.note(n);
                Ok(())
            }
            Step::EnsureKeyfile(p) => i.ensure_keyfile(p),
            Step::FetchConfig(c, w) => i.fetch_config(c, w),
            Step::WriteFile(p, t) => i.write_file(p, t),
            Step::Format(f, w) => i.format(f, w),
            Step::EnrollTpm(dev, key) => i.enroll_tpm(dev, key),
            Step::SealClevis(key, jwe, policy) => i.seal_clevis(key, jwe, policy),
            Step::BindMount(s, d) => i.bind_mount(s, d),
            Step::CopySecret(s, d) => i.copy_secret(s, d),
            Step::Install(s, w, m) => i.install(s, w, m),
            Step::LayConfig(w, d) => i.lay_config(w, d),
            Step::Custom(x) => i.custom(x),
        }
    }
}
