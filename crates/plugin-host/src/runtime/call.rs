//! Calls into a plugin: requests, timers, jobs and dispatched requests.

use super::{Inner, Loaded, Runtime};
use crate::bindings::Plugin;
use crate::bound::Wait;
use crate::imports::HostState;
use crate::wit::{Error, Request, Response};
use std::sync::atomic::Ordering;
use std::sync::{Arc, PoisonError};
use std::time::{Duration, Instant};
use wasmtime::component::ResourceTable;
use wasmtime::{Store, StoreLimitsBuilder};

impl Runtime {
    /// Run every tick that is due once, at the start, one after the other.
    /// Whether all of them ended well: for a host that does its plugins'
    /// work and ends, where [`Runtime::start_timers`] is a daemon's.
    #[must_use]
    pub fn run_start(&self) -> bool {
        self.0.plugins.iter().fold(true, |well, plugin| {
            plugin
                .manifest
                .timers
                .iter()
                .filter(|timer| timer.every.is_none())
                .fold(well, |well, timer| self.0.tick(plugin, &timer.name) && well)
        })
    }

    /// Fire every timer's first tick and keep the periodic ones going.
    pub fn start_timers(&self) {
        for plugin in &self.0.plugins {
            for timer in &plugin.manifest.timers {
                let (rt, plugin, timer) = (self.0.clone(), plugin.clone(), timer.clone());
                let spawned = std::thread::Builder::new()
                    .name(format!("plugin-{}-{}", plugin.manifest.name, timer.name))
                    .spawn(move || match timer.every {
                        None => {
                            rt.tick(&plugin, &timer.name);
                        }
                        Some(every) => loop {
                            std::thread::sleep(Duration::from_secs(every));
                            rt.tick(&plugin, &timer.name);
                        },
                    });
                if let Err(e) = spawned {
                    tracing::error!(error = %e, "could not start a plugin timer");
                }
            }
        }
    }
}

impl Inner {
    /// A fresh instance of `plugin` with `secs` to run.
    fn instantiate(
        self: &Arc<Inner>,
        plugin: &Arc<Loaded>,
        secs: u32,
    ) -> wasmtime::Result<(Store<HostState>, Plugin)> {
        let mib = usize::try_from(plugin.manifest.limits.memory_mib).unwrap_or(usize::MAX);
        let limits = StoreLimitsBuilder::new()
            .memory_size(mib.saturating_mul(1024 * 1024))
            .instances(4)
            .tables(8)
            .memories(2)
            .build();
        let state = HostState {
            rt: self.clone(),
            plugin: plugin.clone(),
            table: ResourceTable::new(),
            limits,
            deadline: Instant::now() + Duration::from_secs(u64::from(secs)),
        };
        let mut store = Store::new(&self.engine, state);
        store.limiter(|s| &mut s.limits);
        let ticks = (u64::from(secs) * 1000) / Wait::Epoch.millis();
        store.set_epoch_deadline(ticks.max(1));
        let instance = plugin.pre.instantiate(&mut store)?;
        Ok((store, instance))
    }

    fn json(status: u16, body: &serde_json::Value) -> Response {
        Response {
            status,
            headers: vec![("content-type".to_string(), "application/json".to_string())],
            body: serde_json::to_vec(body).unwrap_or_default(),
        }
    }

    pub(super) fn handle(self: &Arc<Inner>, plugin: &Arc<Loaded>, request: &Request) -> Response {
        let secs = plugin.manifest.limits.timeout_secs;
        let result = self
            .instantiate(plugin, secs)
            .and_then(|(mut store, i)| i.losos_plugin_handler().call_handle(&mut store, request));
        result.unwrap_or_else(|e| {
            tracing::error!(plugin = %plugin.manifest.name, route = %request.route, error = ?e, "plugin call failed");
            let why = format!("command failed; see the {} journal", self.name);
            Inner::json(500, &serde_json::json!({ "error": why }))
        })
    }

    /// One tick of `timer`, unless one is still running. Whether the plugin
    /// ran it to its end.
    fn tick(self: &Arc<Inner>, plugin: &Arc<Loaded>, timer: &str) -> bool {
        let fresh = plugin
            .ticking
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(timer.to_string());
        if !fresh {
            tracing::debug!(plugin = %plugin.manifest.name, timer, "previous tick still running");
            return false;
        }
        let secs = plugin.manifest.limits.timeout_secs;
        let result = self
            .instantiate(plugin, secs)
            .and_then(|(mut store, i)| i.losos_plugin_background().call_tick(&mut store, timer));
        if let Err(e) = &result {
            tracing::error!(plugin = %plugin.manifest.name, timer, error = ?e, "plugin tick failed");
        }
        plugin
            .ticking
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(timer);
        result.is_ok()
    }

    /// Start `background.run(kind, input)` on a thread of its own, at most
    /// `limits.jobs` of the plugin's at once.
    pub(crate) fn spawn_job(
        self: &Arc<Inner>,
        plugin: &Arc<Loaded>,
        kind: String,
        input: Vec<u8>,
    ) -> Result<(), Error> {
        let limit = plugin.manifest.limits.jobs;
        let mut running = plugin.jobs.load(Ordering::SeqCst);
        loop {
            if running >= limit {
                return Err(Error::Failed(format!(
                    "{limit} jobs of this plugin are already running"
                )));
            }
            match plugin.jobs.compare_exchange(
                running,
                running + 1,
                Ordering::SeqCst,
                Ordering::SeqCst,
            ) {
                Ok(_) => break,
                Err(now) => running = now,
            }
        }
        let (rt, plugin) = (self.clone(), plugin.clone());
        let name = format!("plugin-{}-job", plugin.manifest.name);
        let slot = plugin.clone();
        let spawned = std::thread::Builder::new().name(name).spawn(move || {
            let secs = plugin.manifest.limits.job_secs;
            let result = rt.instantiate(&plugin, secs).and_then(|(mut store, i)| {
                i.losos_plugin_background().call_run(&mut store, &kind, &input)
            });
            if let Err(e) = result {
                tracing::error!(plugin = %plugin.manifest.name, kind, error = ?e, "plugin job failed");
            }
            plugin.jobs.fetch_sub(1, Ordering::SeqCst);
        });
        spawned.map(|_| ()).map_err(|e| {
            // The thread never ran, so it never gave its slot back.
            slot.jobs.fetch_sub(1, Ordering::SeqCst);
            Error::Failed(format!("starting the job: {e}"))
        })
    }

    /// Route a request a plugin made with `dispatch.call`.
    pub(crate) fn dispatch(self: &Arc<Inner>, request: Request) -> Result<Response, Error> {
        let host = self.host();
        let Some(matched) = self.route(&request.method, &request.path) else {
            if let Some(answer) = host.and_then(|h| h.call(&request)) {
                return Ok(answer);
            }
            return Ok(Inner::json(
                404,
                &serde_json::json!({ "error": "not found" }),
            ));
        };
        let host = host.ok_or_else(|| Error::Failed("dispatch is not ready".to_string()))?;
        if let Err(why) = host.authorize(&request.caller, &request.method, &matched.route.path) {
            return Ok(Inner::json(403, &serde_json::json!({ "error": why })));
        }
        let request = Request {
            route: matched.route.path.clone(),
            params: matched.params,
            ..request
        };
        Ok(self.handle(&matched.plugin, &request))
    }
}
