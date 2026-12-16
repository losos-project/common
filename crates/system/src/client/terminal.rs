//! polkit's text agent for the terminal a call comes from.

use std::{
    io::{self, IsTerminal, Read},
    os::fd::AsRawFd,
    process::{Child, Command, Stdio},
};

use nix::{
    fcntl::{FcntlArg, FdFlag, OFlag, fcntl},
    unistd::pipe2,
};

/// `pkttyagent`, registered for this terminal's session as a fallback: a
/// desktop's own agent still answers first. It stays until dropped.
pub struct Terminal(Child);

impl Terminal {
    /// Starts it when input is a terminal and it is installed, and waits
    /// until it has registered, so polkit can find it when a call needs it.
    #[must_use]
    pub fn start() -> Option<Self> {
        if !io::stdin().is_terminal() {
            return None;
        }
        let (ready, notify) = pipe2(OFlag::O_CLOEXEC).ok()?;
        // The agent closes its end of the pipe once it is registered. Only
        // that end crosses into it.
        fcntl(&notify, FcntlArg::F_SETFD(FdFlag::empty())).ok()?;
        let child = Command::new("pkttyagent")
            .args(["--notify-fd", &notify.as_raw_fd().to_string(), "--fallback"])
            .stdout(Stdio::null())
            .spawn()
            .ok()?;
        drop(notify);
        // End of file is the answer; nothing is written.
        let _ = std::fs::File::from(ready).read(&mut [0]);
        Some(Self(child))
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
