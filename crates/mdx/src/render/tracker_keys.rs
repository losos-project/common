//! The small pieces `<Issue>` and `<Board>` are written with: issue and
//! project keys, the states a board names, the query of its link, and the
//! words of the links.

use crate::date::Lang;
use std::fmt::Write;

/// The words the two links are written with.
#[derive(Clone, Copy)]
pub(super) enum Word {
    Issue,
    Issues,
}

impl Word {
    /// The word in the document's language; German takes the English.
    pub(super) fn of(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (Word::Issue, Lang::Sk) => "Úloha",
            (Word::Issues, Lang::Sk) => "Úlohy",
            (Word::Issue, Lang::En | Lang::De) => "Issue",
            (Word::Issues, Lang::En | Lang::De) => "Issues",
        }
    }
}

/// A query string, each value percent-encoded.
pub(super) struct Query(pub(super) String);

impl Query {
    /// Adds `key=value`, unless the value is empty.
    pub(super) fn push(&mut self, key: &str, value: &str) {
        if value.is_empty() {
            return;
        }
        self.0.push(if self.0.is_empty() { '?' } else { '&' });
        self.0.push_str(key);
        self.0.push('=');
        for byte in value.bytes() {
            if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b',') {
                self.0.push(char::from(byte));
            } else {
                let _ = write!(self.0, "%{byte:02X}");
            }
        }
    }
}

/// What `state` names, as the tracker's categories.
pub(super) struct States<'s>(pub(super) &'s str);

impl States<'_> {
    /// The categories, each once, comma separated; unknown words dropped.
    pub(super) fn categories(&self) -> String {
        let mut out: Vec<&str> = Vec::new();
        for word in self.0.split(',').map(str::trim) {
            let add: &[&str] = match word {
                "closed" => &["done", "canceled"],
                "backlog" => &["backlog"],
                "unstarted" => &["unstarted"],
                "started" => &["started"],
                "done" => &["done"],
                "canceled" => &["canceled"],
                "open" | "active" => &["active"],
                _ => &[],
            };
            for category in add {
                if !out.contains(category) {
                    out.push(category);
                }
            }
        }
        out.join(",")
    }
}

/// An issue's key (`LOS-12`), or a project's (`LOS`) without the number.
pub(super) struct Key<'k>(pub(super) &'k str);

impl Key<'_> {
    /// A project's key in upper case: a letter, then one to five more.
    pub(super) fn project(&self) -> Option<String> {
        let key = self.0.trim().to_ascii_uppercase();
        let ok = (2..=6).contains(&key.len())
            && key.starts_with(|first: char| first.is_ascii_uppercase())
            && key
                .bytes()
                .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit());
        ok.then_some(key)
    }

    /// An issue's key: a project's, `-`, and a number that is not zero.
    pub(super) fn issue(&self) -> Option<String> {
        let (project, number) = self.0.trim().rsplit_once('-')?;
        let project = Key(project).project()?;
        let ok = !number.is_empty()
            && number.len() <= 9
            && number.bytes().all(|byte| byte.is_ascii_digit());
        let nonzero = !number.trim_start_matches('0').is_empty();
        (ok && nonzero).then(|| format!("{project}-{number}"))
    }
}
