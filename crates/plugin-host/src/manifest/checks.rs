//! The manifest's rules that need no expansion: locks, timers, limits and
//! the config key the host keeps for itself.

use super::Manifest;
use super::raw::Raw;
use super::rules::Rules;
use crate::error::{LoadError, LoadResult};

impl Manifest {
    pub(super) fn check_rest(raw: &Raw) -> LoadResult<()> {
        for l in &raw.locks {
            if !Rules::is_name(l) {
                return Err(LoadError::new(format!("{l:?} is not a lock name")));
            }
        }
        for t in &raw.timers {
            if !Rules::is_name(&t.name) {
                return Err(LoadError::new(format!("{:?} is not a timer name", t.name)));
            }
            if t.every == Some(0) {
                return Err(LoadError::new(format!(
                    "timer {}: every must be at least 1 second",
                    t.name
                )));
            }
        }
        let limits = &raw.limits;
        if limits.memory_mib == 0 || limits.memory_mib > 1024 {
            return Err(LoadError::new("limits.memoryMiB must be 1 to 1024"));
        }
        if limits.timeout_secs == 0 || limits.job_secs == 0 || limits.jobs == 0 {
            return Err(LoadError::new("limits must be at least 1"));
        }
        if raw.config.contains_key(Manifest::host_name_key()) {
            return Err(LoadError::new(format!(
                "config key {} is the host's own",
                Manifest::host_name_key()
            )));
        }
        Ok(())
    }
}
