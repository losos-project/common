//! Named locks, shared by every plugin that lists them.

use crate::wit::Error;
use std::collections::HashMap;
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::Instant;

/// The `lock.guard` resource. Dropping it, or the call ending, releases.
pub struct LockGuard(Arc<NamedLock>);

impl Drop for LockGuard {
    fn drop(&mut self) {
        let mut held = self.0.held.lock().unwrap_or_else(PoisonError::into_inner);
        *held = false;
        self.0.freed.notify_one();
    }
}

/// One named lock.
#[derive(Default)]
pub struct NamedLock {
    held: Mutex<bool>,
    freed: Condvar,
}

/// Every named lock there is.
#[derive(Default)]
pub struct Locks(Mutex<HashMap<String, Arc<NamedLock>>>);

impl Locks {
    fn get(&self, name: &str) -> Arc<NamedLock> {
        let mut all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        all.entry(name.to_string()).or_default().clone()
    }

    /// Wait until `until` for `name`.
    ///
    /// # Errors
    /// [`Error::TimedOut`] when another holder keeps it past `until`.
    pub fn acquire(&self, name: &str, until: Instant) -> Result<LockGuard, Error> {
        let lock = self.get(name);
        let mut held = lock.held.lock().unwrap_or_else(PoisonError::into_inner);
        while *held {
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Err(Error::TimedOut);
            }
            held = lock
                .freed
                .wait_timeout(held, left)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
        *held = true;
        drop(held);
        Ok(LockGuard(lock))
    }
}
