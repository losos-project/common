//! Starting curl for a request and reading its head.

use super::{Endpoints, Exchange, Head, Target};
use crate::bound::{Bound, Wait};
use crate::wit::Error;
use crate::wit::http::Outgoing;
use std::io::{Read, Write};
use std::process::{Child, Stdio};
use std::time::{Duration, Instant};

impl Endpoints<'_> {
    /// curl's command line for `req` to `target`, finishing by `until`.
    fn curl(
        req: &Outgoing,
        target: &Target,
        until: Instant,
    ) -> Result<std::process::Command, Error> {
        let method = req.method.to_ascii_uppercase();
        if method.is_empty() || !method.bytes().all(|b| b.is_ascii_uppercase()) {
            return Err(Error::Denied(format!("{} is not a method", req.method)));
        }
        let secs = until
            .saturating_duration_since(Instant::now())
            .as_secs_f64()
            .max(0.1);
        let mut cmd = std::process::Command::new("curl");
        // `--disable` counts only in front: no ~/.curlrc decides for a plugin.
        // `--globoff`: `{a,b}` in a URL is one request, not two.
        cmd.args([
            "--disable",
            "--globoff",
            "--silent",
            "--show-error",
            "--dump-header",
            "-",
            "--request",
        ])
        .arg(&method)
        .args(["--max-redirs", "0", "--proto", "=http,https", "--max-time"])
        .arg(format!("{secs:.1}"))
        // curl must not add a body type of its own to a raw body.
        .args(["--header", "Expect:"]);
        if let Some(sock) = &target.socket {
            cmd.arg("--unix-socket").arg(sock);
        }
        for (k, v) in &req.headers {
            if k.is_empty()
                || !k
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
                || v.contains(['\r', '\n', '\0'])
            {
                return Err(Error::Denied(format!(
                    "{k:?} is not a header curl can send"
                )));
            }
            cmd.arg("--header").arg(format!("{k}: {v}"));
        }
        if !req.body.is_empty() {
            cmd.args(["--data-binary", "@-"]);
        }
        cmd.arg("--").arg(&target.url);
        cmd.stdin(if req.body.is_empty() {
            Stdio::null()
        } else {
            Stdio::piped()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
        Ok(cmd)
    }

    /// Start `req` and read its head. Interim `1xx` heads are skipped.
    ///
    /// # Errors
    /// Denied, curl failed, or the deadline passed first.
    pub fn send(&self, req: &Outgoing, deadline: Instant) -> Result<Exchange, Error> {
        let target = self.allow(&req.url)?;
        let timeout = req.timeout_ms.map_or(Wait::Http.duration(), |ms| {
            Duration::from_millis(u64::from(ms))
        });
        let until = (Instant::now() + timeout).min(deadline);
        let mut child = Endpoints::curl(req, &target, until)?
            .spawn()
            .map_err(|e| Error::Failed(format!("starting curl: {e}")))?;
        if let Some(mut stdin) = child.stdin.take() {
            let body = req.body.clone();
            std::thread::spawn(move || {
                let _ = stdin.write_all(&body);
            });
        }
        Endpoints::head(child, &target, until)
    }

    /// Read until a head that is not 1xx is complete.
    fn head(mut child: Child, target: &Target, until: Instant) -> Result<Exchange, Error> {
        let (Some(mut stdout), Some(mut stderr)) = (child.stdout.take(), child.stderr.take())
        else {
            let _ = child.kill();
            return Err(Error::Failed("curl has no pipes".to_string()));
        };
        let mut buf: Vec<u8> = Vec::new();
        let mut chunk = [0u8; 8192];
        loop {
            if let Some(end) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                let text = String::from_utf8_lossy(&buf[..end]).into_owned();
                let rest = buf[end + 4..].to_vec();
                let Some(head) = Head::parse(&text) else {
                    let _ = child.kill();
                    return Err(Error::Failed("the answer's head is not HTTP".to_string()));
                };
                if (100..200).contains(&head.status) {
                    buf = rest;
                    continue;
                }
                return Ok(Exchange {
                    status: head.status,
                    headers: head.headers,
                    child,
                    stdout,
                    pending: rest,
                    until,
                });
            }
            if buf.len() > Bound::MaxHead.bytes() {
                let _ = child.kill();
                return Err(Error::Failed("the answer's head is too long".to_string()));
            }
            match stdout.read(&mut chunk) {
                Ok(0) => {
                    let status = child.wait().ok();
                    let mut why = String::new();
                    let _ = stderr.read_to_string(&mut why);
                    return match status.and_then(|s| s.code()) {
                        Some(28) => Err(Error::TimedOut),
                        _ => Err(Error::Failed(format!("{}: {}", target.url, why.trim()))),
                    };
                }
                Ok(n) => buf.extend_from_slice(&chunk[..n]),
                Err(e) => return Err(Error::Failed(format!("reading the answer: {e}"))),
            }
        }
    }
}
