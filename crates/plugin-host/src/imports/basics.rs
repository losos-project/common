//! `log`, `clock`, `random` and `config`.

use super::HostState;
use crate::bound::Bound;
use crate::manifest::Manifest;
use crate::wit::{clock, config, log, random, types};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

impl types::Host for HostState {}

impl log::Host for HostState {
    fn log(&mut self, level: log::Level, message: String) -> wasmtime::Result<()> {
        let plugin = self.name();
        match level {
            log::Level::Trace => tracing::trace!(plugin, "{message}"),
            log::Level::Debug => tracing::debug!(plugin, "{message}"),
            log::Level::Info => tracing::info!(plugin, "{message}"),
            log::Level::Warn => tracing::warn!(plugin, "{message}"),
            log::Level::Error => tracing::error!(plugin, "{message}"),
        }
        Ok(())
    }
}

impl clock::Host for HostState {
    fn now(&mut self) -> wasmtime::Result<u64> {
        Ok(SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs()))
    }

    fn now_ms(&mut self) -> wasmtime::Result<u64> {
        Ok(SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX)))
    }

    fn monotonic_ms(&mut self) -> wasmtime::Result<u64> {
        Ok(u64::try_from(self.rt.started.elapsed().as_millis()).unwrap_or(u64::MAX))
    }

    fn sleep_ms(&mut self, ms: u32) -> wasmtime::Result<()> {
        let until = self.until(Some(ms), Duration::ZERO);
        std::thread::sleep(until.saturating_duration_since(Instant::now()));
        Ok(())
    }
}

impl random::Host for HostState {
    fn bytes(&mut self, len: u32) -> wasmtime::Result<Vec<u8>> {
        let len = usize::try_from(len)
            .unwrap_or(usize::MAX)
            .min(Bound::RandomBytes.bytes());
        let mut out = vec![0u8; len];
        rustix::rand::getrandom(&mut out, rustix::rand::GetRandomFlags::empty())
            .map_err(|e| wasmtime::Error::msg(format!("getrandom: {e}")))?;
        Ok(out)
    }
}

impl config::Host for HostState {
    fn get(&mut self, key: String) -> wasmtime::Result<Option<String>> {
        if key == Manifest::host_name_key() {
            return Ok(Some(self.rt.name.clone()));
        }
        Ok(self.plugin.manifest.config.get(&key).cloned())
    }
}
