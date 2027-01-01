//! Loading: trust, manifests, compiling, and the deadlines' clock.

use super::{Code, Inner, Loaded, Runtime};
use crate::bindings::{Plugin, PluginPre};
use crate::bound::Wait;
use crate::error::{LoadError, LoadResult};
use crate::imports::{HostState, Locks};
use crate::manifest::{Env, Manifest};
use crate::trust::{Found, Trust};
use std::path::Path;
use std::sync::atomic::AtomicU32;
use std::sync::{Arc, Mutex};
use std::time::Instant;
use wasmtime::Engine;
use wasmtime::component::{Component, HasSelf, Linker};

impl Runtime {
    /// Every plugin in `dir` under `trust`, with `${VAR}`s from `env`, for
    /// the daemon called `name` (plugins read it as `host-name`).
    ///
    /// # Errors
    /// The first plugin that fails a check, a parse or compiling.
    pub fn load(dir: &Path, trust: &Trust, env: Env<'_>, name: &str) -> LoadResult<Runtime> {
        Runtime::load_as(Code::Native, dir, trust, env, name)
    }

    /// As [`Runtime::load`], with the plugins' code as `code` has it.
    ///
    /// # Errors
    /// The first plugin that fails a check, a parse or compiling.
    pub fn load_as(
        code: Code,
        dir: &Path,
        trust: &Trust,
        env: Env<'_>,
        name: &str,
    ) -> LoadResult<Runtime> {
        let found = trust.discover(dir)?;
        Runtime::with(code, found, env, name)
    }

    /// No plugins at all: a host with only its own routes.
    ///
    /// # Errors
    /// Wasmtime would not start.
    pub fn empty(name: &str) -> LoadResult<Runtime> {
        Runtime::with(Code::Native, Vec::new(), &|_| None, name)
    }

    fn with(code: Code, found: Vec<Found>, env: Env<'_>, name: &str) -> LoadResult<Runtime> {
        let engine = code.engine()?;
        let mut linker: Linker<HostState> = Linker::new(&engine);
        Plugin::add_to_linker::<HostState, HasSelf<HostState>>(&mut linker, |s| s)
            .map_err(|e| LoadError::new(format!("linking the host: {e:?}")))?;
        let mut plugins: Vec<Arc<Loaded>> = Vec::new();
        for f in found {
            let loaded = Runtime::one(&engine, &linker, &f, env, name)?;
            if let Some((route, other)) = loaded.manifest.routes.iter().find_map(|route| {
                plugins
                    .iter()
                    .find(|p| {
                        p.manifest
                            .routes
                            .iter()
                            .any(|r| r.method == route.method && r.path == route.path)
                    })
                    .map(|p| (route, p))
            }) {
                return Err(LoadError::new(format!(
                    "{} {} is claimed by both {} and {}",
                    route.method, route.path, other.manifest.name, loaded.manifest.name
                )));
            }
            plugins.push(Arc::new(loaded));
        }
        // The deadlines' clock.
        let ticker = engine.weak();
        std::thread::Builder::new()
            .name("plugin-epoch".to_string())
            .spawn(move || {
                loop {
                    std::thread::sleep(Wait::Epoch.duration());
                    match ticker.upgrade() {
                        Some(engine) => engine.increment_epoch(),
                        None => return,
                    }
                }
            })
            .map_err(|e| LoadError::new(format!("starting the epoch thread: {e}")))?;
        Ok(Runtime(Arc::new(Inner {
            engine,
            plugins,
            locks: Locks::default(),
            started: Instant::now(),
            name: name.to_string(),
            host: Mutex::new(None),
        })))
    }

    /// Parse one plugin's manifest and compile its component.
    fn one(
        engine: &Engine,
        linker: &Linker<HostState>,
        f: &Found,
        env: Env<'_>,
        host: &str,
    ) -> LoadResult<Loaded> {
        let started = Instant::now();
        let json = std::fs::read(&f.manifest)
            .map_err(|e| LoadError::new(format!("reading {}: {e}", f.manifest.display())))?;
        let manifest = Manifest::parse(&json, &f.name, env)
            .map_err(|e| e.within(&format!("plugin {}", f.name)))?;
        let bytes = std::fs::read(&f.wasm)
            .map_err(|e| LoadError::new(format!("reading {}: {e}", f.wasm.display())))?;
        let component = Component::new(engine, &bytes)
            .map_err(|e| LoadError::new(format!("compiling plugin {}: {e:?}", f.name)))?;
        let pre = linker
            .instantiate_pre(&component)
            .and_then(PluginPre::new)
            .map_err(|e| {
                LoadError::new(format!(
                    "plugin {} does not fit {host}'s imports: {e:?}",
                    f.name
                ))
            })?;
        tracing::info!(
            plugin = %f.name,
            routes = manifest.routes.len(),
            ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
            "plugin loaded"
        );
        Ok(Loaded {
            manifest,
            pre,
            cache: Mutex::default(),
            jobs: AtomicU32::new(0),
            ticking: Mutex::default(),
        })
    }
}
