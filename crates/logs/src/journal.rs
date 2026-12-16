//! Reading the journal through `journalctl --output=json`.
//!
//! journalctl rather than the journal files: it is the one reader systemd
//! keeps compatible with its own format, and `--unit` also takes the lines
//! PID 1 writes about a unit. Output is read a line at a time and the
//! process stopped once enough lines are in.

use crate::catalogue::Units;
use crate::entry::Entry;
use crate::query::{Query, Span};
use crate::redact::Redactor;
use std::io::{BufRead, BufReader, Read};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};

/// What a search found, oldest first.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Page {
    pub entries: Vec<Entry>,
    /// The cursor to ask for older lines with, when there are more.
    pub older: Option<String>,
    /// The cursor to follow on from.
    pub newer: Option<String>,
}

/// What one pass over journalctl's output gathered.
struct Scan {
    found: Vec<Entry>,
    /// Lines read.
    lines: usize,
    /// Stopped before journalctl ran out.
    cut: bool,
}

/// The journal, read with one `journalctl` program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Journal {
    journalctl: PathBuf,
}

impl Journal {
    #[must_use]
    pub fn new(journalctl: PathBuf) -> Self {
        Self { journalctl }
    }

    /// The most lines one search reads before it gives up on finding more.
    #[must_use]
    pub fn scan_max() -> usize {
        200_000
    }

    /// Runs the search. The text filter runs on redacted lines, never as
    /// `--grep`: a search must not find a secret by letters the page hides.
    ///
    /// # Errors
    ///
    /// journalctl could not start, or failed before it found anything.
    pub fn read(&self, q: &Query, redactor: &Redactor) -> Result<Page, String> {
        if matches!(&q.units, Units::Named(u) if u.is_empty()) {
            return Ok(Page::default());
        }
        let mut child = Command::new(&self.journalctl)
            .args(q.args())
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("journalctl: {e}"))?;
        let mut scan = Self::scan(&mut child, q, redactor)?;
        if scan.cut {
            let _ = child.kill();
        }
        let status = child.wait().map_err(|e| format!("journalctl: {e}"))?;
        let mut complaint = String::new();
        if let Some(mut err) = child.stderr.take() {
            let _ = err.read_to_string(&mut complaint);
        }
        if !scan.cut && !status.success() && scan.found.is_empty() {
            // An earlier boot this journal does not hold is nothing to
            // show, not a failure.
            if complaint.contains("boot") && q.span == Some(Span::Previous) {
                return Ok(Page::default());
            }
            let first = complaint
                .lines()
                .map(str::trim)
                .find(|l| !l.is_empty())
                .unwrap_or("journalctl failed");
            return Err(redactor.line(first));
        }
        let more = scan.found.len() > q.limit;
        scan.found.truncate(q.limit);
        Ok(Self::page(q, scan, more))
    }

    /// Reads `child`'s output until `q.limit` lines past the filter, or
    /// [`Journal::scan_max`] lines in all.
    fn scan(child: &mut Child, q: &Query, redactor: &Redactor) -> Result<Scan, String> {
        let stdout = child.stdout.take().ok_or("journalctl: no output")?;
        let needle = q.text.to_lowercase();
        let mut scan = Scan {
            found: Vec::new(),
            lines: 0,
            cut: false,
        };
        for line in BufReader::new(stdout).lines() {
            let Ok(line) = line else { break };
            scan.lines += 1;
            if let Some(e) = Entry::parse(&line, redactor)
                && (needle.is_empty() || e.message.to_lowercase().contains(&needle))
            {
                scan.found.push(e);
                if scan.found.len() > q.limit {
                    scan.cut = true;
                    break;
                }
            }
            if scan.lines >= Self::scan_max() {
                scan.cut = true;
                break;
            }
        }
        Ok(scan)
    }

    /// The page `scan` makes, oldest first.
    fn page(q: &Query, scan: Scan, more: bool) -> Page {
        let mut found = scan.found;
        if let Some(after) = &q.after {
            return Page {
                newer: Some(
                    found
                        .last()
                        .map_or_else(|| after.clone(), |e| e.cursor.clone()),
                ),
                entries: found,
                older: None,
            };
        }
        found.reverse();
        Page {
            older: (more || scan.lines >= Self::scan_max())
                .then(|| found.first().map(|e| e.cursor.clone()))
                .flatten(),
            newer: found.last().map(|e| e.cursor.clone()),
            entries: found,
        }
    }
}
