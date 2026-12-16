//! A job's unit name, and the report a finished backup leaves.

use serde::{Deserialize, Serialize};

/// Which script a job runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// The backup script.
    Backup,
    /// The restore script.
    Restore,
}

impl Kind {
    /// `backup` or `restore`.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Backup => "backup",
            Kind::Restore => "restore",
        }
    }

    /// The transient unit a job runs as, `<prefix>-backup-<job>`: one per
    /// job, so a poll never reads an earlier run's outcome in the moment
    /// before the new unit is active.
    #[must_use]
    pub fn unit(self, prefix: &str, job: &str) -> String {
        format!("{prefix}-{}-{job}", self.as_str())
    }
}

/// What the backup script writes to `last.json` after a successful run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    /// When, in Unix seconds.
    pub time: u64,
    /// restic's snapshot id, in hex.
    pub snapshot: String,
    /// Files read.
    #[serde(default)]
    pub files: u64,
    /// Bytes read.
    #[serde(default)]
    pub bytes: u64,
}

impl Report {
    /// Read the report. An unreadable one is "no backup yet", never an
    /// error: a page must load on a machine that has never backed up.
    #[must_use]
    pub fn parse(text: &str) -> Option<Report> {
        let r: Report = serde_json::from_str(text).ok()?;
        let ok = !r.snapshot.is_empty()
            && r.snapshot.len() <= 64
            && r.snapshot.bytes().all(|b| b.is_ascii_hexdigit());
        ok.then_some(r)
    }
}
