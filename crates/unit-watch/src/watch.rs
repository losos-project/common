//! The watcher loop, a start with a watcher, and the re-attach.

use std::thread::JoinHandle;

use crate::{End, LaunchFailed, Patience, Poll, Record, Units};

/// Watching jobs' units.
pub struct Watch;

impl Watch {
    /// Watch `job`'s unit until it ends, then tell `record`. Blocking: run
    /// it on its own thread. A wait resets the patience for polls that make
    /// no sense; [`Patience::UnknownPolls`] of them in a row end it as
    /// [`End::Vanished`].
    pub fn run(job: &str, units: &mut dyn Units, record: &dyn Record) {
        let mut unknowns = 0u32;
        loop {
            match units.poll(job) {
                Poll::Wait => {
                    unknowns = 0;
                    units.pause();
                }
                Poll::Unknown if unknowns < Patience::UnknownPolls.count() => {
                    unknowns += 1;
                    units.pause();
                }
                Poll::Unknown => return record.finished(job, End::Vanished),
                Poll::Done(code) => return record.finished(job, End::Exited(code)),
            }
        }
    }

    /// Start `job`'s unit and watch it on a thread of its own. When the
    /// unit does not start, `record` hears it at once and no watcher runs.
    /// Drop the handle to detach the watcher; join it to wait.
    ///
    /// # Errors
    /// [`LaunchFailed`] when the unit did not start.
    pub fn spawn<U: Units, R: Record>(
        job: &str,
        mut units: U,
        record: R,
    ) -> Result<JoinHandle<()>, LaunchFailed> {
        if let Err(detail) = units.launch(job) {
            record.launch_failed(job, &detail);
            return Err(LaunchFailed(detail));
        }
        let job = job.to_string();
        Ok(std::thread::spawn(move || {
            Watch::run(&job, &mut units, &record);
        }))
    }

    /// At start, re-attach a watcher to the job `record` says is running:
    /// a daemon restarted mid-job lost the thread that watched it, and the
    /// record would say "running" for ever. `None` when nothing runs.
    pub fn reattach<U: Units, R: Record>(mut units: U, record: R) -> Option<JoinHandle<()>> {
        let job = record.in_flight()?;
        Some(std::thread::spawn(move || {
            Watch::run(&job, &mut units, &record);
        }))
    }
}
