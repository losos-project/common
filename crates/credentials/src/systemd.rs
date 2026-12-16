//! The real seal: `systemd-creds` and `systemctl`.

use std::io::{self, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Stdio};

use crate::{Key, Seal};

/// `systemd-creds` with the value on stdin, never in an argument vector,
/// and `systemctl try-restart` for the readers.
pub struct SystemdCreds;

impl SystemdCreds {
    /// `authelia-losos` -> `authelia-losos.service`; a name with a suffix
    /// stays as it is.
    #[must_use]
    pub fn unit_name(unit: &str) -> String {
        if unit.contains('.') {
            unit.to_string()
        } else {
            format!("{unit}.service")
        }
    }

    fn failed(what: &str, status: std::process::ExitStatus, stderr: &[u8]) -> io::Error {
        io::Error::other(format!(
            "{what} exited {status}: {}",
            String::from_utf8_lossy(stderr).trim()
        ))
    }
}

impl Seal for SystemdCreds {
    fn seal(&self, name: &str, key: Key, value: &[u8], out: &Path) -> io::Result<()> {
        let tmp = out.with_extension("new");
        let _ = std::fs::remove_file(&tmp);
        let mut child = Command::new("systemd-creds")
            .arg("--no-ask-password")
            .arg(format!("--with-key={}", key.as_arg()))
            // No PCR binding: a machine that updates its firmware and kernel
            // unattended has nobody there to unseal by hand.
            .arg("--tpm2-pcrs=")
            .arg(format!("--name={name}"))
            .arg("encrypt")
            .arg("-")
            .arg(&tmp)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()?;
        if let Some(mut stdin) = child.stdin.take() {
            stdin.write_all(value)?;
        }
        let output = child.wait_with_output()?;
        if !output.status.success() {
            let _ = std::fs::remove_file(&tmp);
            return Err(SystemdCreds::failed(
                "systemd-creds encrypt",
                output.status,
                &output.stderr,
            ));
        }
        // systemd-creds writes its output 0644; a sealed secret is root's
        // alone, as the boot unit leaves its own.
        std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600))?;
        std::fs::rename(&tmp, out)
    }

    fn open(&self, name: &str, path: &Path) -> io::Result<Vec<u8>> {
        let output = Command::new("systemd-creds")
            .arg("--no-ask-password")
            .arg(format!("--name={name}"))
            .arg("decrypt")
            .arg(path)
            .arg("-")
            .stdin(Stdio::null())
            .output()?;
        if !output.status.success() {
            return Err(SystemdCreds::failed(
                "systemd-creds decrypt",
                output.status,
                &output.stderr,
            ));
        }
        Ok(output.stdout)
    }

    fn restart(&self, units: &[String]) -> io::Result<()> {
        if units.is_empty() {
            return Ok(());
        }
        // --no-block: a reader that takes its time to stop must not hold the
        // caller, and a daemon must never wait on a restart of itself.
        let status = Command::new("systemctl")
            .arg("--no-block")
            .arg("try-restart")
            .arg("--")
            .args(units.iter().map(|u| SystemdCreds::unit_name(u)))
            .status()?;
        if status.success() {
            Ok(())
        } else {
            Err(io::Error::other(format!(
                "systemctl try-restart exited {status}"
            )))
        }
    }
}
