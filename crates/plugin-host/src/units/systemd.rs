//! Starting, reading and stopping the units, with systemd's own tools.

use super::UnitGrant;
use crate::wit::Error;
use crate::wit::units::{Spec, UnitState};

impl UnitGrant<'_> {
    /// Start `spec` with `systemd-run`.
    ///
    /// # Errors
    /// Denied, or `systemd-run` failed.
    pub fn start(&self, spec: &Spec) -> Result<(), Error> {
        let args = self.launch_args(spec)?;
        let out = std::process::Command::new("systemd-run")
            .args(&args)
            .output()
            .map_err(|e| Error::Failed(format!("running systemd-run: {e}")))?;
        if !out.status.success() {
            return Err(Error::Failed(format!(
                "systemd-run exited {}: {}",
                out.status,
                String::from_utf8_lossy(&out.stderr).trim()
            )));
        }
        Ok(())
    }

    /// Where the unit `name` is.
    ///
    /// # Errors
    /// Denied, or `systemctl` failed.
    pub fn state(&self, name: &str) -> Result<UnitState, Error> {
        self.checked(name)?;
        let unit = format!("{name}.service");
        let out = std::process::Command::new("systemctl")
            .args(["show", &unit, "--value", "-p", "LoadState"])
            .args(["-p", "ActiveState", "-p", "ExecMainStatus"])
            .output()
            .map_err(|e| Error::Failed(format!("running systemctl: {e}")))?;
        let text = String::from_utf8_lossy(&out.stdout);
        let mut lines = text.lines();
        match (lines.next(), lines.next(), lines.next()) {
            (Some(load), Some(active), Some(status)) => {
                Ok(UnitState::classify(load, active, status))
            }
            _ => Err(Error::Failed(format!("systemctl show {name}: {text:?}"))),
        }
    }

    /// Stop the unit `name`, without waiting.
    ///
    /// # Errors
    /// Denied, or `systemctl stop` failed.
    pub fn stop(&self, name: &str) -> Result<(), Error> {
        self.checked(name)?;
        let status = std::process::Command::new("systemctl")
            .args(["stop", "--no-block", &format!("{name}.service")])
            .status()
            .map_err(|e| Error::Failed(format!("running systemctl stop: {e}")))?;
        if !status.success() {
            return Err(Error::Failed(format!("systemctl stop exited {status}")));
        }
        Ok(())
    }
}

impl UnitState {
    /// `systemctl show -p LoadState -p ActiveState -p ExecMainStatus`, read.
    #[must_use]
    pub fn classify(load: &str, active: &str, status: &str) -> UnitState {
        if load.trim() == "not-found" {
            return UnitState::Absent;
        }
        match active.trim() {
            "active" | "activating" | "deactivating" | "reloading" => UnitState::Running,
            "failed" => UnitState::Failed,
            "inactive" => match status.trim().parse::<i32>() {
                Ok(0) => UnitState::Succeeded,
                Ok(_) => UnitState::Failed,
                Err(_) => UnitState::Absent,
            },
            _ => UnitState::Absent,
        }
    }
}
