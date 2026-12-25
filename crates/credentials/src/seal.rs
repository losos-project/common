//! The two seams the caller implements: sealing and randomness.

use std::io;
use std::path::Path;

use crate::Key;

/// Sealing, opening and restarting, behind one seam. [`crate::SystemdCreds`]
/// is the real one; [`crate::FakeSeal`] keeps the value behind a marker.
pub trait Seal: Send + Sync {
    /// Seal `value` under `name` into `out`, replacing it atomically. A
    /// value sealed here survives a power cut the moment this returns.
    ///
    /// # Errors
    /// When the value could not be sealed or put in place.
    fn seal(&self, name: &str, key: Key, value: &[u8], out: &Path) -> io::Result<()>;

    /// Open the file at `path`, sealed under `name`.
    ///
    /// # Errors
    /// When the file does not open under that name.
    fn open(&self, name: &str, path: &Path) -> io::Result<Vec<u8>>;

    /// Restart the units that read a credential that changed.
    ///
    /// # Errors
    /// When the restart could not be asked for.
    fn restart(&self, units: &[String]) -> io::Result<()>;
}

/// The random source new values come from: the system's, in the caller's
/// choice of library.
pub trait Entropy: Send + Sync {
    /// Fill `bytes` with random bytes.
    ///
    /// # Errors
    /// When the random source fails.
    fn fill(&self, bytes: &mut [u8]) -> io::Result<()>;
}

/// A shared seal, so a test can keep a handle on the one it hands over.
impl<T: Seal + ?Sized> Seal for std::sync::Arc<T> {
    fn seal(&self, name: &str, key: Key, value: &[u8], out: &Path) -> io::Result<()> {
        (**self).seal(name, key, value, out)
    }

    fn open(&self, name: &str, path: &Path) -> io::Result<Vec<u8>> {
        (**self).open(name, path)
    }

    fn restart(&self, units: &[String]) -> io::Result<()> {
        (**self).restart(units)
    }
}
