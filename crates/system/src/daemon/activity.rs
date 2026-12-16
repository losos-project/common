//! How busy the daemon is, so that it can leave when nobody needs it.

use std::{
    sync::{
        Mutex, PoisonError,
        atomic::{AtomicUsize, Ordering},
    },
    time::{Duration, Instant},
};

/// How long the daemon waits, and how often it looks.
#[derive(Clone, Copy)]
pub(super) enum Timing {
    /// With nothing to do for this long, it leaves the bus.
    Idle,
    /// It looks at whether it is idle this often.
    Check,
}

impl Timing {
    pub(super) const fn duration(self) -> Duration {
        match self {
            Self::Idle => Duration::from_mins(1),
            Self::Check => Duration::from_secs(5),
        }
    }
}

/// How many calls are in flight, and when the last one ended.
pub(super) struct Activity {
    calls: AtomicUsize,
    last: Mutex<Instant>,
}

/// One call in flight; see [`Activity::enter`].
pub(super) struct Busy<'a>(&'a Activity);

impl Activity {
    pub(super) fn new() -> Self {
        Self {
            calls: AtomicUsize::new(0),
            last: Mutex::new(Instant::now()),
        }
    }

    /// Counts a call until the returned guard drops.
    pub(super) fn enter(&self) -> Busy<'_> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        Busy(self)
    }

    pub(super) fn busy(&self) -> bool {
        self.calls.load(Ordering::SeqCst) > 0
    }

    /// Zero while a call is in flight, else the time since the last ended.
    pub(super) fn idle_for(&self) -> Duration {
        if self.busy() {
            return Duration::ZERO;
        }
        self.last
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .elapsed()
    }
}

impl Drop for Busy<'_> {
    fn drop(&mut self) {
        *self.0.last.lock().unwrap_or_else(PoisonError::into_inner) = Instant::now();
        self.0.calls.fetch_sub(1, Ordering::SeqCst);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_call_in_flight_is_never_idle() {
        let activity = Activity::new();
        {
            let _busy = activity.enter();
            assert!(activity.busy());
            assert_eq!(activity.idle_for(), Duration::ZERO);
        }
        assert!(!activity.busy());
    }
}
