//! The one line of a job's log a page shows.

use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use crate::LogBound;

/// The last line of a log.
pub struct Tail;

impl Tail {
    /// The last non-empty line of `lines`, trimmed and capped at
    /// [`LogBound::LineChars`] characters; empty when there is none.
    #[must_use]
    pub fn last_line(lines: &[String]) -> String {
        let cap = usize::try_from(LogBound::LineChars.value()).unwrap_or(usize::MAX);
        lines
            .iter()
            .map(|l| l.trim())
            .rfind(|l| !l.is_empty())
            .map(|l| l.chars().take(cap).collect())
            .unwrap_or_default()
    }

    /// The last non-empty line of the file at `path`, reading only its last
    /// [`LogBound::WindowBytes`]. A character cut at the window's start only
    /// spoils the first line read, never the last. A file that does not
    /// read is no line, not an error.
    #[must_use]
    pub fn of_file(path: &Path) -> String {
        Tail::read_window(path).map_or_else(String::new, |text| {
            let lines: Vec<String> = text.lines().map(str::to_string).collect();
            Tail::last_line(&lines)
        })
    }

    fn read_window(path: &Path) -> Option<String> {
        let mut file = std::fs::File::open(path).ok()?;
        let size = file.metadata().ok()?.len();
        let window = LogBound::WindowBytes.value();
        if size > window {
            file.seek(SeekFrom::Start(size - window)).ok()?;
        }
        let mut buf = Vec::new();
        file.read_to_end(&mut buf).ok()?;
        Some(String::from_utf8_lossy(&buf).into_owned())
    }
}
