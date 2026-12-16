//! A request on its way: curl started, its head read, the body to come.

use crate::wit::Error;
use std::io::Read;
use std::process::{Child, ChildStdout};
use std::time::Instant;

/// An answer's status line and headers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Head {
    pub status: u16,
    pub headers: Vec<(String, String)>,
}

impl Head {
    /// Split `HTTP/1.1 200 OK\r\nk: v\r\n…` into a status and headers.
    #[must_use]
    pub fn parse(head: &str) -> Option<Head> {
        let mut lines = head.split("\r\n");
        let status = lines.next()?.split_whitespace().nth(1)?.parse().ok()?;
        let headers = lines
            .filter(|l| !l.is_empty())
            .filter_map(|l| l.split_once(':'))
            .map(|(k, v)| (k.trim().to_ascii_lowercase(), v.trim().to_string()))
            .collect();
        Some(Head { status, headers })
    }
}

/// curl with its head read.
pub struct Exchange {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub(super) child: Child,
    pub(super) stdout: ChildStdout,
    /// Body bytes read past the head.
    pub(super) pending: Vec<u8>,
    pub(super) until: Instant,
}

impl Exchange {
    /// Up to `max` more bytes of body; `None` at the end.
    ///
    /// # Errors
    /// The deadline passed, or curl failed mid-body.
    pub fn read(&mut self, max: usize) -> Result<Option<Vec<u8>>, Error> {
        let max = max.clamp(1, 1024 * 1024);
        if !self.pending.is_empty() {
            let n = max.min(self.pending.len());
            return Ok(Some(self.pending.drain(..n).collect()));
        }
        if Instant::now() >= self.until {
            let _ = self.child.kill();
            return Err(Error::TimedOut);
        }
        let mut buf = vec![0u8; max];
        match self.stdout.read(&mut buf) {
            Ok(0) => {
                let status = self
                    .child
                    .wait()
                    .map_err(|e| Error::Failed(format!("curl: {e}")))?;
                match status.code() {
                    Some(0) => Ok(None),
                    Some(28) => Err(Error::TimedOut),
                    _ => Err(Error::Failed(format!("curl exited {status} mid-body"))),
                }
            }
            Ok(n) => {
                buf.truncate(n);
                Ok(Some(buf))
            }
            Err(e) => Err(Error::Failed(format!("reading the answer: {e}"))),
        }
    }

    /// The rest of the body, at most `max` bytes or an error.
    ///
    /// # Errors
    /// As [`Exchange::read`], or a body larger than `max`.
    pub fn read_all(&mut self, max: u64) -> Result<Vec<u8>, Error> {
        let mut out = Vec::new();
        while let Some(chunk) = self.read(256 * 1024)? {
            out.extend_from_slice(&chunk);
            if u64::try_from(out.len()).unwrap_or(u64::MAX) > max {
                let _ = self.child.kill();
                return Err(Error::Failed(format!(
                    "the answer is larger than {max} bytes"
                )));
            }
        }
        Ok(out)
    }
}

impl Drop for Exchange {
    fn drop(&mut self) {
        // An unread body: nobody wants the rest.
        if let Ok(None) = self.child.try_wait() {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}
