//! What outlives a call: locks, the cache, jobs, and calls to the host.

use crate::{Request, Response};

use crate::wit::lock::Guard;

/// Named locks shared by every plugin whose manifest lists them.
pub struct Lock;

impl Lock {
    /// Wait up to 10 s for `name`; held until the guard drops.
    ///
    /// # Errors
    ///
    /// What the host refused or could not do, as [`crate::Error`].
    pub fn acquire(name: &str) -> crate::Result<Guard> {
        crate::wit::lock::acquire(name, None).map_err(Into::into)
    }

    /// Run `f` holding `name`.
    ///
    /// # Errors
    ///
    /// What the host refused or could not do, as [`crate::Error`].
    pub fn with<T>(name: &str, f: impl FnOnce() -> T) -> crate::Result<T> {
        let guard = Lock::acquire(name)?;
        let out = f();
        drop(guard);
        Ok(out)
    }
}

/// A little memory that outlives a call, in the host, gone at its restart.
pub struct Cache;

impl Cache {
    #[must_use]
    pub fn get(key: &str) -> Option<Vec<u8>> {
        crate::wit::cache::get(key)
    }

    /// Keep `value` at most `ttl_secs` seconds; 0 keeps it until evicted.
    pub fn set(key: &str, value: &[u8], ttl_secs: u32) {
        crate::wit::cache::set(key, value, ttl_secs);
    }

    pub fn remove(key: &str) {
        crate::wit::cache::remove(key);
    }

    /// A JSON value from the cache.
    #[must_use]
    pub fn get_json<T: serde::de::DeserializeOwned>(key: &str) -> Option<T> {
        Cache::get(key).and_then(|b| serde_json::from_slice(&b).ok())
    }

    /// A JSON value into the cache.
    pub fn set_json<T: serde::Serialize>(key: &str, value: &T, ttl_secs: u32) {
        if let Ok(bytes) = serde_json::to_vec(value) {
            Cache::set(key, &bytes, ttl_secs);
        }
    }
}

/// Work that runs after the call answers: this plugin's
/// [`crate::Plugin::run`], in a fresh instance on a host thread.
pub struct Jobs;

impl Jobs {
    /// Start `kind` with `input`.
    ///
    /// # Errors
    ///
    /// What the host refused or could not do, as [`crate::Error`].
    pub fn spawn(kind: &str, input: &[u8]) -> crate::Result<()> {
        crate::wit::jobs::spawn(kind, input).map_err(Into::into)
    }
}

/// The host's own routes, called as a given caller. Only for a manifest
/// with `dispatch: true`.
pub struct Dispatch;

impl Dispatch {
    /// Route `request` as if it had arrived, its caller included.
    ///
    /// # Errors
    ///
    /// What the host refused or could not do, as [`crate::Error`].
    pub fn call(request: Request) -> crate::Result<Response> {
        crate::wit::dispatch::call(&request.into_wit())
            .map(Response::from_wit)
            .map_err(Into::into)
    }
}
