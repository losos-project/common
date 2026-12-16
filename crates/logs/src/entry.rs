//! One line of the journal, as journalctl's JSON output gives it.

use crate::redact::Redactor;
use serde_json::Value;

/// One line of the journal, redacted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub cursor: String,
    pub usec: u64,
    /// The unit that wrote it, or the program for one outside any unit.
    pub unit: String,
    pub pid: Option<u32>,
    /// journald's priority, 0 (emergency) to 7 (debug).
    pub priority: u8,
    pub message: String,
}

/// When a line was written, in the machine's own time zone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stamp {
    /// `2026-10-29`.
    pub date: String,
    /// `12:00:01`.
    pub time: String,
    /// RFC 3339, for `<time datetime>`.
    pub rfc3339: String,
}

impl Entry {
    /// One line of journalctl's output, redacted; `None` for one that is
    /// not an entry.
    #[must_use]
    pub fn parse(line: &str, redactor: &Redactor) -> Option<Self> {
        let v: Value = serde_json::from_str(line).ok()?;
        let text = |key: &str| v[key].as_str().filter(|s| !s.is_empty());
        let cursor = text("__CURSOR")?.to_string();
        let usec = text("__REALTIME_TIMESTAMP")?.parse().ok()?;
        let message = Self::message(&v["MESSAGE"]);
        let kernel = text("_TRANSPORT") == Some("kernel");
        // What PID 1 says about a unit belongs to that unit.
        let unit = match (text("_SYSTEMD_UNIT"), text("UNIT")) {
            _ if kernel => "kernel",
            (Some("init.scope") | None, Some(unit)) | (Some(unit), _) => unit,
            (None, None) => text("SYSLOG_IDENTIFIER")
                .or_else(|| text("_COMM"))
                .unwrap_or("?"),
        }
        .to_string();
        Some(Self {
            cursor,
            usec,
            unit,
            pid: if kernel {
                None
            } else {
                text("_PID").and_then(|p| p.parse().ok())
            },
            priority: text("PRIORITY").and_then(|p| p.parse().ok()).unwrap_or(6),
            message: redactor.line(message.trim_end()),
        })
    }

    /// A message as text: one that is not UTF-8 comes as its bytes.
    fn message(v: &Value) -> String {
        match v {
            Value::String(s) => s.clone(),
            Value::Array(bytes) => String::from_utf8_lossy(
                &bytes
                    .iter()
                    .filter_map(|b| b.as_u64().and_then(|b| u8::try_from(b).ok()))
                    .collect::<Vec<u8>>(),
            )
            .into_owned(),
            _ => String::new(),
        }
    }

    /// When it was written, in the machine's own time zone.
    #[must_use]
    pub fn stamp(&self) -> Stamp {
        let at = i64::try_from(self.usec)
            .ok()
            .and_then(chrono::DateTime::from_timestamp_micros)
            .unwrap_or_default()
            .with_timezone(&chrono::Local);
        Stamp {
            date: at.format("%Y-%m-%d").to_string(),
            time: at.format("%H:%M:%S").to_string(),
            rfc3339: at.to_rfc3339_opts(chrono::SecondsFormat::Secs, false),
        }
    }

    /// journald's name for the priority, as a bug report wants one.
    #[must_use]
    pub fn level(&self) -> &'static str {
        match self.priority {
            0 => "emerg",
            1 => "alert",
            2 => "crit",
            3 => "err",
            4 => "warning",
            5 => "notice",
            6 => "info",
            _ => "debug",
        }
    }

    /// The entry as one line of plain text, for a download or a problem
    /// report: `2026-10-29 12:00:01 lososd.service[123] err: message`.
    #[must_use]
    pub fn text(&self) -> String {
        let at = self.stamp();
        let who = match self.pid {
            Some(pid) => format!("{}[{pid}]", self.unit),
            None => self.unit.clone(),
        };
        format!(
            "{} {} {who} {}: {}\n",
            at.date,
            at.time,
            self.level(),
            self.message.replace('\n', "\n    ")
        )
    }
}
