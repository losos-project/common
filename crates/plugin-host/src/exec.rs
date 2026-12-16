//! The `exec` import: programs the manifest lists, run to completion with a
//! clean environment, never through a shell.

use crate::bound::{Bound, Wait};
use crate::files::Files;
use crate::manifest::{ExecRule, FileRoot};
use crate::wit::Error;
use crate::wit::exec::{Command, Output};
use std::io::{Read, Write};
use std::os::unix::process::CommandExt;
use std::process::Stdio;
use std::time::{Duration, Instant};

/// A plugin's `exec` grant and the roots a working directory must lie in.
#[derive(Debug, Clone, Copy)]
pub struct Runner<'a> {
    pub rules: &'a [ExecRule],
    pub roots: &'a [FileRoot],
}

impl Runner<'_> {
    /// Environment a plugin may not set: what would change which code runs.
    fn forbidden_env(key: &str) -> bool {
        key.is_empty()
            || key.contains('=')
            || key.contains('\0')
            || key == "PATH"
            || key.starts_with("LD_")
            || key == "BASH_ENV"
            || key == "ENV"
    }

    /// The primary group of `uid`, from `/etc/passwd`.
    fn primary_gid(uid: u32) -> Option<u32> {
        let passwd = std::fs::read_to_string("/etc/passwd").ok()?;
        passwd.lines().find_map(|line| {
            let fields: Vec<&str> = line.split(':').collect();
            (fields.len() >= 4 && fields[2].parse::<u32>().ok() == Some(uid))
                .then(|| fields[3].parse::<u32>().ok())
                .flatten()
        })
    }

    /// Read a pipe to its end, keeping at most [`Bound::MaxOutput`] bytes.
    fn drain(mut r: impl Read + Send + 'static) -> std::thread::JoinHandle<Vec<u8>> {
        std::thread::spawn(move || {
            let mut kept = Vec::new();
            let mut buf = vec![0u8; 64 * 1024];
            loop {
                match r.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        let room = Bound::MaxOutput.bytes().saturating_sub(kept.len());
                        kept.extend_from_slice(&buf[..n.min(room)]);
                    }
                }
            }
            kept
        })
    }

    /// The process `cmd` asks for, if the manifest allows all of it.
    fn prepare(&self, cmd: &Command) -> Result<std::process::Command, Error> {
        let rule = self
            .rules
            .iter()
            .find(|r| r.program == cmd.program)
            .ok_or_else(|| {
                Error::Denied(format!(
                    "{} is not on the manifest's exec list",
                    cmd.program
                ))
            })?;
        if cmd.args.iter().any(|a| a.contains('\0')) {
            return Err(Error::Denied("an argument holds a NUL".to_string()));
        }
        let mut c = std::process::Command::new(&cmd.program);
        c.args(&cmd.args)
            .env_clear()
            .stdin(if cmd.stdin.is_some() {
                Stdio::piped()
            } else {
                Stdio::null()
            })
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if let Ok(path) = std::env::var("PATH") {
            c.env("PATH", path);
        }
        for (k, v) in &cmd.env {
            if Runner::forbidden_env(k) || v.contains('\0') {
                return Err(Error::Denied(format!("{k} cannot be set for a program")));
            }
            c.env(k, v);
        }
        if let Some(dir) = &cmd.cwd {
            c.current_dir(Files(self.roots).resolve(dir, false)?.path);
        } else {
            c.current_dir("/");
        }
        if let Some(uid) = cmd.uid {
            if !rule.uids.contains(&uid) {
                return Err(Error::Denied(format!(
                    "{} may not run as uid {uid}",
                    cmd.program
                )));
            }
            let gid = Runner::primary_gid(uid)
                .ok_or_else(|| Error::Failed(format!("uid {uid} has no passwd entry")))?;
            // std drops the supplementary groups when root sets a uid.
            c.gid(gid).uid(uid);
        }
        Ok(c)
    }

    /// Run `cmd` if the manifest allows it, until it ends or `deadline`.
    ///
    /// # Errors
    /// Denied, failed to start, or timed out (the program is killed).
    pub fn run(&self, cmd: &Command, deadline: Instant) -> Result<Output, Error> {
        let mut c = self.prepare(cmd)?;
        let timeout = cmd.timeout_ms.map_or(Wait::Exec.duration(), |ms| {
            Duration::from_millis(u64::from(ms))
        });
        let until = (Instant::now() + timeout).min(deadline);
        let mut child = c
            .spawn()
            .map_err(|e| Error::Failed(format!("starting {}: {e}", cmd.program)))?;
        if let (Some(input), Some(mut stdin)) = (cmd.stdin.clone(), child.stdin.take()) {
            std::thread::spawn(move || {
                let _ = stdin.write_all(&input);
            });
        }
        let out = child.stdout.take().map(Runner::drain);
        let err = child.stderr.take().map(Runner::drain);
        let status = loop {
            match child.try_wait() {
                Ok(Some(status)) => break status,
                Ok(None) if Instant::now() >= until => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(Error::TimedOut);
                }
                Ok(None) => std::thread::sleep(Duration::from_millis(10)),
                Err(e) => return Err(Error::Failed(format!("waiting for {}: {e}", cmd.program))),
            }
        };
        let joined = |h: Option<std::thread::JoinHandle<Vec<u8>>>| {
            h.and_then(|h| h.join().ok()).unwrap_or_default()
        };
        Ok(Output {
            status: status.code().unwrap_or(-1),
            stdout: joined(out),
            stderr: joined(err),
        })
    }
}
