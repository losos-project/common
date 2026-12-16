//! `lock`, `cache`, `jobs` and `dispatch`.

use super::{HostState, LockGuard};
use crate::bound::Wait;
use crate::wit::Error;
use crate::wit::{cache, dispatch, jobs, lock, types};
use std::time::Duration;
use wasmtime::component::Resource;

impl lock::HostGuard for HostState {
    fn drop(&mut self, guard: Resource<LockGuard>) -> wasmtime::Result<()> {
        self.table.delete(guard)?;
        Ok(())
    }
}

impl lock::Host for HostState {
    fn acquire(
        &mut self,
        name: String,
        timeout_ms: Option<u32>,
    ) -> wasmtime::Result<Result<Resource<LockGuard>, Error>> {
        if !self.plugin.manifest.locks.contains(&name) {
            let why = format!("{name} is not on the manifest's locks");
            return Ok(self.noted("lock.acquire", Err(Error::Denied(why))));
        }
        let until = self.until(timeout_ms, Wait::Lock.duration());
        match self.rt.locks.acquire(&name, until) {
            Ok(guard) => Ok(Ok(self.table.push(guard)?)),
            Err(e) => Ok(Err(e)),
        }
    }
}

impl cache::Host for HostState {
    fn get(&mut self, key: String) -> wasmtime::Result<Option<Vec<u8>>> {
        Ok(self.plugin.cache().get(&key))
    }

    fn set(&mut self, key: String, value: Vec<u8>, ttl_secs: u32) -> wasmtime::Result<()> {
        let ttl = (ttl_secs > 0).then(|| Duration::from_secs(u64::from(ttl_secs)));
        self.plugin.cache().set(&key, value, ttl);
        Ok(())
    }

    fn remove(&mut self, key: String) -> wasmtime::Result<()> {
        self.plugin.cache().remove(&key);
        Ok(())
    }
}

impl jobs::Host for HostState {
    fn spawn(&mut self, kind: String, input: Vec<u8>) -> wasmtime::Result<Result<(), Error>> {
        let r = self.rt.spawn_job(&self.plugin, kind, input);
        Ok(self.noted("jobs.spawn", r))
    }
}

impl dispatch::Host for HostState {
    fn call(
        &mut self,
        request: types::Request,
    ) -> wasmtime::Result<Result<types::Response, Error>> {
        if !self.plugin.manifest.dispatch {
            let why = "the manifest does not grant dispatch".to_string();
            return Ok(self.noted("dispatch.call", Err(Error::Denied(why))));
        }
        Ok(self.rt.dispatch(request))
    }
}
