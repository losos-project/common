//! What a plugin's imports do: one [`HostState`] per call, holding the
//! plugin's manifest, and an implementation of every interface of `wit/`
//! that checks the manifest before it acts.

mod basics;
mod cache;
mod files;
mod http;
mod locks;
mod programs;
mod shared;

pub use cache::Cache;
pub use locks::{LockGuard, Locks, NamedLock};

use crate::net::Exchange;
use crate::runtime::{Inner, Loaded};
use crate::wit::Error;
use std::sync::Arc;
use std::time::{Duration, Instant};
use wasmtime::component::ResourceTable;

/// The state of one call: which plugin, its deadline, and the resources it
/// holds.
pub struct HostState {
    pub(crate) rt: Arc<Inner>,
    pub(crate) plugin: Arc<Loaded>,
    pub(crate) table: ResourceTable,
    pub(crate) limits: wasmtime::StoreLimits,
    pub(crate) deadline: Instant,
}

/// The `http.body` resource: an exchange whose body is still arriving.
pub struct BodyStream(pub(crate) Exchange);

impl HostState {
    fn name(&self) -> &str {
        &self.plugin.manifest.name
    }

    /// The earlier of `ms` from now (`default` when absent) and the call's
    /// deadline.
    fn until(&self, ms: Option<u32>, default: Duration) -> Instant {
        let wanted = ms.map_or(default, |ms| Duration::from_millis(u64::from(ms)));
        (Instant::now() + wanted).min(self.deadline)
    }

    /// Note a refusal in the journal: a denied call is a plugin bug or worse.
    fn noted<T>(&self, what: &str, r: Result<T, Error>) -> Result<T, Error> {
        if let Err(Error::Denied(why)) = &r {
            tracing::warn!(plugin = self.name(), what, "denied: {why}");
        }
        r
    }
}
