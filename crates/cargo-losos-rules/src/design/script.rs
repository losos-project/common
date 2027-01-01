//! The strings of a script: JavaScript, TypeScript or Python, read letter by
//! letter and not as a syntax tree. A string that never ends on its line is
//! a regular expression's quote, and no string.

use super::literal::Literal;
use super::rule::{Breach, DesignRule};
use super::settings::Settings;

/// Which comments and strings a script has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Dialect {
    JavaScript,
    Python,
}

/// Reads one script.
pub(crate) struct Script<'a> {
    rest: &'a str,
    line: usize,
    dialect: Dialect,
}

impl<'a> Script<'a> {
    /// What its strings take for granted.
    pub(crate) fn check(text: &'a str, dialect: Dialect, settings: &Settings) -> Vec<Breach> {
        let mut script = Script {
            rest: text,
            line: 1,
            dialect,
        };
        let mut breaches = Vec::new();
        while let Some((line, text)) = script.next_string() {
            if let Some(rule) = Literal::new(text).breaks() {
                breaches.push(Breach::new(rule, line, format!("{text:?}")));
            }
            if let Some((name, instead)) = settings.named_in(text) {
                let what = format!("{text:?} names {name:?}: {instead}");
                breaches.push(Breach::new(DesignRule::HardcodedName, line, what));
            }
        }
        breaches
    }

    /// The next string and the line it starts on.
    fn next_string(&mut self) -> Option<(usize, &'a str)> {
        loop {
            self.skip(self.rest.find(['"', '\'', '`', '/', '#'])?);
            if let Some(end) = self.comment() {
                self.skip(end);
                continue;
            }
            let quote = self.rest.chars().next()?;
            let line = self.line;
            let inside = &self.rest[1..];
            let end = match quote {
                '"' | '\'' => Self::closing(inside, quote, false),
                '`' if self.dialect == Dialect::JavaScript => Self::closing(inside, quote, true),
                _ => None,
            };
            let Some(end) = end else {
                self.skip(1);
                continue;
            };
            self.skip(end + 2);
            return Some((line, &inside[..end]));
        }
    }

    fn skip(&mut self, bytes: usize) {
        let (gone, rest) = self.rest.split_at(bytes);
        self.line += gone.matches('\n').count();
        self.rest = rest;
    }

    /// How long the comment is that starts here. Python's strings in three
    /// quotes are documentation or a file's text, and count as one.
    fn comment(&self) -> Option<usize> {
        let (opening, closing) = match self.dialect {
            Dialect::JavaScript => [("//", "\n"), ("/*", "*/")].into_iter(),
            Dialect::Python => [("#", "\n"), ("\"\"\"", "\"\"\"")].into_iter(),
        }
        .find(|(opening, _)| self.rest.starts_with(opening))?;
        let inside = &self.rest[opening.len()..];
        let length = inside.find(closing).map(|end| end + closing.len());
        Some(opening.len() + length.unwrap_or(inside.len()))
    }

    /// Where the string that `quote` ends is over.
    fn closing(inside: &str, quote: char, lines: bool) -> Option<usize> {
        let mut escaped = false;
        for (at, letter) in inside.char_indices() {
            if escaped {
                escaped = false;
            } else if letter == '\\' {
                escaped = true;
            } else if letter == quote {
                return Some(at);
            } else if letter == '\n' && !lines {
                return None;
            }
        }
        None
    }
}
