//! Log lines in a report: a fenced block that keeps the newest lines, folded
//! away under a summary.

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

/// Lines of output, oldest first, as a report carries them.
pub trait LogLines {
    /// A fenced block of the lines, keeping the newest when they do not fit
    /// in `budget` characters.
    #[must_use]
    fn fenced(&self, budget: usize) -> String;

    /// A `<details>` section holding the [`fenced`](LogLines::fenced)
    /// lines under `summary`, or nothing when there are none.
    #[must_use]
    fn details(&self, summary: &str, budget: usize) -> String;

    /// How many lines, in words: `1 line`, `12 lines`.
    #[must_use]
    fn counted(&self) -> String;
}

impl LogLines for [String] {
    fn fenced(&self, budget: usize) -> String {
        let mut kept = Vec::new();
        let mut used = 0;
        for line in self.iter().rev() {
            used += line.len() + 1;
            if used > budget {
                kept.push("… (earlier lines left out)".to_owned());
                break;
            }
            kept.push(line.clone());
        }
        kept.reverse();
        // A line of backticks in the output would close the fence.
        format!(
            "````text\n{}\n````",
            kept.join("\n").replace("````", "` ` ` `")
        )
    }

    fn details(&self, summary: &str, budget: usize) -> String {
        if self.is_empty() {
            return String::new();
        }
        format!(
            "\n<details><summary>{summary}</summary>\n\n{}\n\n</details>\n",
            self.fenced(budget)
        )
    }

    fn counted(&self) -> String {
        match self.len() {
            1 => "1 line".to_owned(),
            n => format!("{n} lines"),
        }
    }
}
