//! What one look at a unit says.

use std::process::Command;

/// What one poll of the unit told the watcher.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Poll {
    /// Still running: keep waiting.
    Wait,
    /// The unit's state made no sense, or could not be read.
    Unknown,
    /// Finished with this exit code.
    Done(i32),
}

impl Poll {
    /// Read `systemctl show --value -p ActiveState -p ExecMainStatus`'s two
    /// values.
    #[must_use]
    pub fn of_state(active_state: &str, exec_main_status: &str) -> Poll {
        let code = exec_main_status.trim().parse::<i32>().ok();
        match active_state.trim() {
            "active" | "activating" | "deactivating" | "reloading" => Poll::Wait,
            // A failed unit is always a verdict; 1 when the status does not
            // read, so a failure is never taken for success.
            "failed" => Poll::Done(code.unwrap_or(1)),
            "inactive" => code.map_or(Poll::Unknown, Poll::Done),
            _ => Poll::Unknown,
        }
    }

    /// Read one `systemctl show` run's stdout; `None` is a run that could
    /// not start. That is [`Poll::Unknown`], not [`Poll::Wait`]: a wait
    /// resets the watcher's patience, so a `systemctl` that never runs
    /// would hold the job at "running" for ever.
    #[must_use]
    pub fn of_show(stdout: Option<&str>) -> Poll {
        let Some(stdout) = stdout else {
            return Poll::Unknown;
        };
        let mut lines = stdout.lines();
        match (lines.next(), lines.next()) {
            (Some(active), Some(status)) => Poll::of_state(active, status),
            _ => Poll::Unknown,
        }
    }

    /// Ask `systemctl` what the unit called `unit` is doing.
    #[must_use]
    pub fn of_unit(unit: &str) -> Poll {
        let stdout = Command::new("systemctl")
            .args([
                "show",
                unit,
                "--value",
                "-p",
                "ActiveState",
                "-p",
                "ExecMainStatus",
            ])
            .output()
            .ok()
            .map(|out| String::from_utf8_lossy(&out.stdout).into_owned());
        Poll::of_show(stdout.as_deref())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn running_states_mean_wait() {
        for s in ["active", "activating", "deactivating", "reloading"] {
            assert_eq!(Poll::of_state(s, "0"), Poll::Wait);
        }
    }

    #[test]
    fn a_failed_unit_is_exit_one_when_its_status_does_not_read() {
        assert_eq!(Poll::of_state("failed", ""), Poll::Done(1));
        assert_eq!(Poll::of_state("failed", "3"), Poll::Done(3));
    }

    #[test]
    fn inactive_needs_a_readable_status() {
        assert_eq!(Poll::of_state("inactive", "0"), Poll::Done(0));
        assert_eq!(Poll::of_state("inactive", "junk"), Poll::Unknown);
    }

    #[test]
    fn an_unknown_state_or_output_is_unknown() {
        assert_eq!(Poll::of_state("", ""), Poll::Unknown);
        assert_eq!(Poll::of_state("something-else", "0"), Poll::Unknown);
        assert_eq!(Poll::of_show(None), Poll::Unknown);
        assert_eq!(Poll::of_show(Some("active\n")), Poll::Unknown);
        assert_eq!(Poll::of_show(Some("failed\n100\n")), Poll::Done(100));
    }
}
