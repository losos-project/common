//! Stand-ins for tests, here and in the caller's own suite.

use std::io;
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU8, Ordering};

use crate::{Entropy, Key, Seal};

/// A seal whose "sealed" file is the value behind a marker line, so a test
/// sees that a value went in without a TPM. Restarts are only recorded.
#[derive(Default)]
pub struct FakeSeal {
    /// Every unit a restart was asked for, in order.
    pub restarted: Mutex<Vec<String>>,
}

impl Seal for FakeSeal {
    fn seal(&self, name: &str, key: Key, value: &[u8], out: &Path) -> io::Result<()> {
        let mut sealed = format!("fake-sealed {name} {}\n", key.as_arg()).into_bytes();
        sealed.extend_from_slice(value);
        std::fs::write(out, sealed)
    }

    fn open(&self, name: &str, path: &Path) -> io::Result<Vec<u8>> {
        let bytes = std::fs::read(path)?;
        let split = bytes
            .iter()
            .position(|b| *b == b'\n')
            .ok_or_else(|| io::Error::other("not sealed"))?;
        let header = String::from_utf8_lossy(&bytes[..split]);
        if header.split(' ').nth(1) != Some(name) {
            return Err(io::Error::other("sealed under another name"));
        }
        Ok(bytes[split + 1..].to_vec())
    }

    fn restart(&self, units: &[String]) -> io::Result<()> {
        self.restarted
            .lock()
            .map_err(|_| io::Error::other("a test panicked holding the record"))?
            .extend(units.iter().cloned());
        Ok(())
    }
}

/// Bytes that are different on every call and never random: each fill
/// counts up from where the last one stopped.
#[derive(Default)]
pub struct CountingEntropy(AtomicU8);

impl Entropy for CountingEntropy {
    fn fill(&self, bytes: &mut [u8]) -> io::Result<()> {
        for byte in bytes {
            *byte = self.0.fetch_add(1, Ordering::Relaxed);
        }
        Ok(())
    }
}
