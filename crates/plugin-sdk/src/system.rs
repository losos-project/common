//! The journal, time, randomness and the manifest's configuration.

use crate::wit::log::{Level, log};
use std::fmt::Write;

/// Lines in the journal, under the plugin's name.
pub struct Log;

impl Log {
    pub fn trace(message: &str) {
        log(Level::Trace, message);
    }

    pub fn debug(message: &str) {
        log(Level::Debug, message);
    }

    pub fn info(message: &str) {
        log(Level::Info, message);
    }

    pub fn warn(message: &str) {
        log(Level::Warn, message);
    }

    pub fn error(message: &str) {
        log(Level::Error, message);
    }
}

/// Time. `std::time::SystemTime::now` panics on wasm32; use these.
pub struct Clock;

impl Clock {
    /// Seconds since the Unix epoch.
    #[must_use]
    pub fn now() -> u64 {
        crate::wit::clock::now()
    }

    /// Milliseconds since the Unix epoch.
    #[must_use]
    pub fn now_ms() -> u64 {
        crate::wit::clock::now_ms()
    }

    /// Milliseconds on a clock that never goes back.
    #[must_use]
    pub fn monotonic_ms() -> u64 {
        crate::wit::clock::monotonic_ms()
    }

    /// Block for `ms` milliseconds, within the call's deadline.
    pub fn sleep_ms(ms: u32) {
        crate::wit::clock::sleep_ms(ms);
    }
}

/// The kernel's random numbers.
pub struct Random;

impl Random {
    /// `N` random bytes.
    #[must_use]
    pub fn array<const N: usize>() -> [u8; N] {
        let mut out = [0u8; N];
        Random::fill(&mut out);
        out
    }

    /// Fill `buf` with random bytes, 64 KiB per host call.
    pub fn fill(buf: &mut [u8]) {
        for chunk in buf.chunks_mut(64 * 1024) {
            let len = u32::try_from(chunk.len()).unwrap_or(u32::MAX);
            let bytes = crate::wit::random::bytes(len);
            chunk.copy_from_slice(&bytes[..chunk.len()]);
        }
    }

    /// `n` random bytes as lower-case hex, `2n` characters.
    #[must_use]
    pub fn hex(n: usize) -> String {
        let mut bytes = vec![0u8; n];
        Random::fill(&mut bytes);
        bytes
            .iter()
            .fold(String::with_capacity(2 * n), |mut out, b| {
                let _ = write!(out, "{b:02x}");
                out
            })
    }
}

/// The manifest's `config` table, with `${VAR}` already filled in.
pub struct Config;

impl Config {
    /// One value, or `None` when the manifest has no such key (or its
    /// `${VAR:-}` came out empty).
    #[must_use]
    pub fn get(key: &str) -> Option<String> {
        crate::wit::config::get(key).filter(|v| !v.is_empty())
    }

    /// One value, or `default`.
    #[must_use]
    pub fn get_or(key: &str, default: &str) -> String {
        Config::get(key).unwrap_or_else(|| default.to_string())
    }

    /// The host daemon's name, which the host answers under `host-name`:
    /// a person is sent to its journal by it.
    #[must_use]
    pub fn host_name() -> String {
        Config::get_or("host-name", "host")
    }
}
