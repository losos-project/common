//! What the watcher asks of systemd, and the real answer.

use std::path::PathBuf;

use crate::{Patience, Poll, Transient};

/// Everything a watcher needs from systemd, behind one seam, so a test can
/// script it: no subprocess, no systemd and no waiting on a clock.
pub trait Units: Send + 'static {
    /// Start `job`'s unit. `Err` carries the detail a page shows.
    ///
    /// # Errors
    /// When the unit could not be started.
    fn launch(&mut self, job: &str) -> Result<(), String>;
    /// Ask what `job`'s unit is doing.
    fn poll(&mut self, job: &str) -> Poll;
    /// Sit out the gap between two polls.
    fn pause(&mut self);
}

/// The real [`Units`]: `systemd-run`, `systemctl show` and a real sleep.
/// Job `<job>`'s unit is `<prefix><job>`, described `<description> <job>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Systemd {
    /// Put before the job id to name its unit, such as `losos-rebuild-`.
    pub prefix: String,
    /// Put before the job id to describe its unit.
    pub description: String,
    /// The log every job's output is appended to, if any.
    pub log: Option<PathBuf>,
    /// The command every job runs.
    pub command: Vec<String>,
}

impl Systemd {
    /// `job`'s unit name.
    #[must_use]
    pub fn unit(&self, job: &str) -> String {
        format!("{}{job}", self.prefix)
    }

    /// `job`'s unit, ready to start.
    #[must_use]
    pub fn transient(&self, job: &str) -> Transient {
        Transient {
            unit: self.unit(job),
            description: format!("{} {job}", self.description),
            log: self.log.clone(),
            command: self.command.clone(),
        }
    }
}

impl Units for Systemd {
    fn launch(&mut self, job: &str) -> Result<(), String> {
        self.transient(job).launch()
    }

    fn poll(&mut self, job: &str) -> Poll {
        Poll::of_unit(&self.unit(job))
    }

    fn pause(&mut self) {
        std::thread::sleep(Patience::interval());
    }
}
