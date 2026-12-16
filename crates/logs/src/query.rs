//! One search of the journal, as journalctl's arguments.

use crate::catalogue::Units;

/// When.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Span {
    Boot,
    Previous,
    Hour,
    Day,
    Week,
}

impl Span {
    /// The span a query string names.
    #[must_use]
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "boot" => Self::Boot,
            "previous" => Self::Previous,
            "hour" => Self::Hour,
            "day" => Self::Day,
            "week" => Self::Week,
            _ => return None,
        })
    }

    fn arg(self) -> &'static str {
        match self {
            Self::Boot => "--boot=0",
            Self::Previous => "--boot=-1",
            Self::Hour => "--since=-1h",
            Self::Day => "--since=-1d",
            Self::Week => "--since=-7d",
        }
    }
}

/// How many lines an answer holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Limit {
    /// A page of the logs pane.
    Page,
    /// A downloaded file.
    Download,
    /// An excerpt for a problem report.
    Excerpt,
}

impl Limit {
    /// The lines asked for when a request names no number.
    #[must_use]
    pub fn default_lines(self) -> usize {
        match self {
            Self::Page => 200,
            Self::Download => 5000,
            Self::Excerpt => 50,
        }
    }

    /// The most lines a request may ask for.
    #[must_use]
    pub fn max_lines(self) -> usize {
        match self {
            Self::Page => 1000,
            Self::Download => 20_000,
            Self::Excerpt => 200,
        }
    }
}

/// One search.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Query {
    pub units: Units,
    /// At most this priority: 3 is errors and worse.
    pub priority: u8,
    pub span: Option<Span>,
    /// Lines whose redacted text holds this, ignoring case.
    pub text: String,
    /// Lines older than this cursor, newest first.
    pub before: Option<String>,
    /// Lines newer than this cursor, oldest first (following).
    pub after: Option<String>,
    /// Lines up to this time, in microseconds since 1970 (an excerpt).
    pub until_usec: Option<u64>,
    pub limit: usize,
}

impl Query {
    /// Whether `c` is a journal cursor (`s=…;i=…;b=…`), so it can go on
    /// journalctl's command line.
    #[must_use]
    pub fn cursor(c: &str) -> bool {
        (1..=512).contains(&c.len())
            && c.split(';').all(|part| {
                let mut kv = part.splitn(2, '=');
                matches!(
                    (kv.next(), kv.next()),
                    (Some(k), Some(v)) if k.len() == 1
                        && k.bytes().all(|b| b.is_ascii_lowercase())
                        && !v.is_empty()
                        && v.bytes().all(|b| b.is_ascii_hexdigit())
                )
            })
    }

    /// journalctl's arguments. Never `--grep`: the text filter runs on
    /// redacted lines ([`crate::Journal::read`]).
    #[must_use]
    pub fn args(&self) -> Vec<String> {
        let mut a = vec![
            "--no-pager".to_string(),
            "--quiet".to_string(),
            "--all".to_string(),
            "--output=json".to_string(),
            // journalctl adds the cursor and the time itself.
            "--output-fields=MESSAGE,PRIORITY,_SYSTEMD_UNIT,UNIT,SYSLOG_IDENTIFIER,_COMM,_PID,_TRANSPORT"
                .to_string(),
            format!("--priority={}", self.priority.min(7)),
        ];
        if let Some(span) = self.span {
            a.push(span.arg().to_string());
        }
        if let Some(until) = self.until_usec {
            a.push(format!("--until=@{}", until.div_ceil(1_000_000)));
        }
        match (&self.before, &self.after) {
            (_, Some(after)) => a.push(format!("--after-cursor={after}")),
            (Some(before), None) => {
                a.push("--reverse".to_string());
                a.push(format!("--after-cursor={before}"));
            }
            (None, None) => a.push("--reverse".to_string()),
        }
        match &self.units {
            Units::Named(units) => a.extend(units.iter().map(|u| format!("--unit={u}"))),
            Units::Kernel => a.push("_TRANSPORT=kernel".to_string()),
            Units::All => {}
        }
        a
    }
}
