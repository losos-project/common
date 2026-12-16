//! The `systemd-run` call that starts a job's unit.

use std::path::PathBuf;
use std::process::Command;

/// One transient unit to start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transient {
    /// The unit's name, such as `losos-rebuild-<job>`.
    pub unit: String,
    /// Its description in `systemctl status`.
    pub description: String,
    /// A file that stdout and stderr are appended to, if any.
    pub log: Option<PathBuf>,
    /// The command and its arguments.
    pub command: Vec<String>,
}

impl Transient {
    /// The `systemd-run` arguments, every option before the command.
    ///
    /// `--setenv=PATH` with no value hands the unit the caller's own PATH.
    /// systemd-run resolves a bare command against the caller's PATH, but
    /// PID 1 starts the unit with systemd's compiled-in one, which on NixOS
    /// holds neither `nix` nor `git`.
    #[must_use]
    pub fn args(&self) -> Vec<String> {
        let mut args = vec![
            format!("--unit={}", self.unit),
            format!("--description={}", self.description),
        ];
        if let Some(log) = &self.log {
            let log = log.to_string_lossy();
            args.push(format!("--property=StandardOutput=append:{log}"));
            args.push(format!("--property=StandardError=append:{log}"));
        }
        args.push("--setenv=PATH".to_string());
        args.extend(self.command.iter().cloned());
        args
    }

    /// Start the unit. `Err` carries the detail a page shows.
    ///
    /// # Errors
    /// When `systemd-run` does not run or exits non-zero.
    pub fn launch(&self) -> Result<(), String> {
        match Command::new("systemd-run").args(self.args()).status() {
            Ok(s) if s.success() => Ok(()),
            Ok(s) => Err(format!("systemd-run exited {s}")),
            Err(e) => Err(e.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_option_comes_before_the_command() {
        let unit = Transient {
            unit: "job-unit-1".into(),
            description: "a job 1".into(),
            log: Some("/var/log/job.log".into()),
            command: vec!["true".into(), "--flag".into()],
        };
        let args = unit.args();
        let at = args.iter().position(|a| a == "true").unwrap();
        assert!(args[..at].iter().all(|a| a.starts_with("--")), "{args:?}");
        assert_eq!(args[at..], ["true", "--flag"]);
        assert!(args.contains(&"--setenv=PATH".to_string()));
        assert!(args.contains(&"--property=StandardError=append:/var/log/job.log".into()));
        assert!(
            !args.iter().any(|a| a == "--collect"),
            "the exit code must stay readable"
        );
    }
}
