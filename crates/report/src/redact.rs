//! Taking out of a report what says where a machine is, or whose it is.

use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;

use crate::address::Word;

/// What a report keeps private: the machine's name and the people on it,
/// lower case, the product's own name left out.
pub(crate) struct Private(Vec<String>);

impl Private {
    pub(crate) fn new(names: &[String]) -> Self {
        Self(
            names
                .iter()
                .map(|p| p.trim().to_lowercase())
                // The default name is the product's: it says nothing about
                // whose machine this is, and it is in every unit's name.
                .filter(|p| p.len() >= 3 && p != "losos")
                .collect(),
        )
    }

    /// Characters that end a word.
    fn breaks(c: char) -> bool {
        c.is_whitespace() || "()[],;'\"<>=`".contains(c)
    }

    pub(crate) fn redact(&self, text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        for word in text.split_inclusive(Self::breaks) {
            let end = word.find(Self::breaks).unwrap_or(word.len());
            let (core, sep) = word.split_at(end);
            // A trailing full stop or colon is the sentence's.
            let trimmed = core.trim_end_matches(['.', ':']);
            self.word(trimmed, &mut out);
            out.push_str(&core[trimmed.len()..]);
            out.push_str(sep);
        }
        out
    }

    /// Adds `word` to `out` without what it says about the machine.
    fn word(&self, word: &str, out: &mut String) {
        if let Some((stand_in, after)) = Word(word).replacement() {
            out.push_str(stand_in);
            out.push_str(after);
            return;
        }
        let url = Word(word).url();
        let host = url.and_then(|(head, host, path)| Some((head, host.replacement()?, path)));
        if let Some((head, (stand_in, port), path)) = host {
            out.push_str(&self.names_out(head));
            out.push_str(stand_in);
            out.push_str(port);
            out.push_str(&self.names_out(path));
        } else {
            out.push_str(&self.names_out(word));
        }
    }

    /// `word` with each private name in it as `[name]`: a host name turns up
    /// as `box.local`, `box-1` and `user@box`. `-` and `_` join a name into
    /// a longer one, so a machine called `media` leaves `media-server` be.
    fn names_out(&self, word: &str) -> String {
        let mut out = word.to_owned();
        for name in &self.0 {
            let mut from = 0;
            loop {
                let lower = out.to_lowercase();
                // Lower case that changes the length would put the match
                // somewhere else in the original; such a word keeps it.
                if lower.len() != out.len() || from >= out.len() {
                    break;
                }
                let Some(at) = lower[from..].find(name.as_str()).map(|at| from + at) else {
                    break;
                };
                let joined =
                    |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || "-_".contains(c));
                if joined(out[..at].chars().next_back())
                    || joined(out[at + name.len()..].chars().next())
                {
                    from = at + name.len();
                } else {
                    out.replace_range(at..at + name.len(), "[name]");
                    from = at + "[name]".len();
                }
            }
        }
        out
    }
}
