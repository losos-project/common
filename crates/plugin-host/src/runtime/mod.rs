//! The loaded plugins and their routes.

mod call;
mod code;
mod load;

pub use code::Code;

use crate::bindings::PluginPre;
use crate::imports::{Cache, HostState, Locks};
use crate::manifest::{Manifest, Route};
use crate::route::Pattern;
use crate::wit::{Caller, Request, Response};
use std::collections::HashSet;
use std::sync::atomic::AtomicU32;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Instant;
use wasmtime::Engine;

/// What the caller of the runtime decides: who may reach a route a plugin
/// dispatches to, and the caller's own routes. The host implements it
/// once its routing is up ([`Runtime::set_host`]).
pub trait Host: Send + Sync {
    /// Whether `caller` may call `method` on `route`, held to the same
    /// rule as a call that arrived; `Err` says why not.
    ///
    /// # Errors
    /// The words a 403 carries.
    fn authorize(&self, caller: &Caller, method: &str, route: &str) -> Result<(), String>;

    /// One of the host's own routes, for a dispatched call no plugin
    /// answers; `None` when the host has no such route either.
    fn call(&self, request: &Request) -> Option<Response>;
}

/// A plugin, loaded.
pub struct Loaded {
    pub manifest: Manifest,
    pre: PluginPre<HostState>,
    cache: Mutex<Cache>,
    jobs: AtomicU32,
    ticking: Mutex<HashSet<String>>,
}

impl Loaded {
    pub(crate) fn cache(&self) -> MutexGuard<'_, Cache> {
        self.cache.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// What every call shares.
pub struct Inner {
    engine: Engine,
    plugins: Vec<Arc<Loaded>>,
    pub(crate) locks: Locks,
    pub(crate) started: Instant,
    pub(crate) name: String,
    host: Mutex<Option<Arc<dyn Host>>>,
}

/// The loaded plugins and their routes. Cheap to clone.
#[derive(Clone)]
pub struct Runtime(Arc<Inner>);

/// A route that matched a request.
pub struct Matched {
    pub plugin: Arc<Loaded>,
    pub route: Route,
    pub params: Vec<(String, String)>,
}

impl Runtime {
    /// Where dispatched calls are checked and where those no plugin
    /// answers go. Until it is set they are refused.
    pub fn set_host(&self, host: Arc<dyn Host>) {
        *self.0.host.lock().unwrap_or_else(PoisonError::into_inner) = Some(host);
    }

    #[must_use]
    pub fn plugins(&self) -> &[Arc<Loaded>] {
        &self.0.plugins
    }

    /// The name the host goes by.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.0.name
    }

    /// The largest body any plugin route accepts.
    #[must_use]
    pub fn max_body(&self) -> usize {
        self.0
            .plugins
            .iter()
            .flat_map(|p| p.manifest.routes.iter().map(|r| r.max_body))
            .max()
            .unwrap_or(0)
    }

    /// The route `method path` reaches, if a plugin answers it. The most
    /// literal pattern wins, so `/api/x/new` beats `/api/x/{id}`.
    #[must_use]
    pub fn route(&self, method: &str, path: &str) -> Option<Matched> {
        self.0.route(method, path)
    }

    /// Answer one request. A trap or a deadline is a 500 here and a line in
    /// the journal.
    #[must_use]
    pub fn handle(&self, plugin: &Arc<Loaded>, request: &Request) -> Response {
        self.0.handle(plugin, request)
    }
}

impl Inner {
    fn route(&self, method: &str, path: &str) -> Option<Matched> {
        let mut best: Option<Matched> = None;
        for plugin in &self.plugins {
            for route in plugin.manifest.routes.iter().filter(|r| r.method == method) {
                let Some(params) = Pattern(&route.path).matches(path) else {
                    continue;
                };
                let better = best.as_ref().is_none_or(|b| {
                    Pattern(&route.path).literal_segments()
                        > Pattern(&b.route.path).literal_segments()
                });
                if better {
                    best = Some(Matched {
                        plugin: plugin.clone(),
                        route: route.clone(),
                        params,
                    });
                }
            }
        }
        best
    }

    fn host(&self) -> Option<Arc<dyn Host>> {
        self.host
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}
