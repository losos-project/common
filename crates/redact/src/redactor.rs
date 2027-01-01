//! Finding secrets in text and hiding them in a line.

use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;

use regex::Regex;

use crate::{Found, Kind, Source, clean::Clean, rule::Rule, sink::Sink};

/// Finds secrets in text and hides them in lines.
#[derive(Clone, Debug)]
pub struct Redactor {
    source: Source,
    kinds: Vec<Kind>,
    rules: Vec<(Rule, Regex)>,
    /// Values hidden wherever they appear, whatever they look like.
    literals: Vec<String>,
    replacement: String,
    clean: Option<Clean>,
}

impl Redactor {
    /// A redactor for `source`'s own kinds ([`Source::kinds`]), hiding with
    /// `[hidden]`. Build it once: compiling the patterns is not free.
    #[must_use]
    pub fn new(source: Source) -> Self {
        Self {
            source,
            kinds: source.kinds(),
            rules: Rule::compile(source, &source.kinds()),
            literals: Vec::new(),
            replacement: "[hidden]".to_owned(),
            clean: (source == Source::Log).then(Clean::new),
        }
    }

    /// Looks only for `kinds` instead of the source's own.
    #[must_use]
    pub fn with_kinds(mut self, kinds: &[Kind]) -> Self {
        self.kinds = kinds.to_vec();
        self.rules = Rule::compile(self.source, kinds);
        self
    }

    /// Hides each of `literals` wherever it appears, as a key. Values
    /// shorter than eight bytes are ignored: they would hide words.
    #[must_use]
    pub fn with_literals(mut self, literals: impl IntoIterator<Item = String>) -> Self {
        let trimmed = literals.into_iter().map(|s| s.trim().to_owned());
        self.literals = trimmed.filter(|s| s.len() >= 8).collect();
        self
    }

    /// Hides with `replacement` instead of `[hidden]`.
    #[must_use]
    pub fn with_replacement(mut self, replacement: impl Into<String>) -> Self {
        self.replacement = replacement.into();
        self
    }

    /// Every secret in `text`, sorted, overlapping ones merged into the
    /// first one's kind.
    #[must_use]
    pub fn find(&self, text: &str) -> Vec<Found> {
        let mut sink = Sink::new(&self.kinds);
        for literal in &self.literals {
            for (at, hit) in text.match_indices(literal.as_str()) {
                sink.force(at..at + hit.len(), Kind::Key);
            }
        }
        for (rule, re) in &self.rules {
            rule.scan(re, self.source, text, &mut sink);
        }
        sink.finish()
    }

    /// `line` with its secrets replaced. A log line also loses its escape
    /// sequences and control characters but tabs and newlines.
    #[must_use]
    pub fn line(&self, line: &str) -> String {
        let text = self
            .clean
            .as_ref()
            .map_or_else(|| line.to_owned(), |c| c.line(line));
        let mut out = String::with_capacity(text.len());
        let mut at = 0;
        for found in self.find(&text) {
            if self.hidden(&text, &found) {
                continue;
            }
            out.push_str(&text[at..found.range.start]);
            out.push_str(&self.replacement);
            at = found.range.end;
        }
        out.push_str(&text[at..]);
        out
    }

    /// Whether `found` is no more than the replacement already there, so
    /// that hiding a line twice changes nothing.
    fn hidden(&self, text: &str, found: &Found) -> bool {
        found.range.len() <= self.replacement.len()
            && text[found.range.start..].starts_with(&self.replacement)
    }
}
