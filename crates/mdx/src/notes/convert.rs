//! A Markdown note as MDX, saying the same thing.
//!
//! MDX reads three things Markdown has differently: `{` opens an
//! expression and `<` an element, and it has no raw HTML, no autolinks in
//! angle brackets and no indented code. So the text keeps its words and
//! only those change: braces and angle brackets outside code and maths are
//! escaped, an HTML comment becomes a %%comment%%, the few elements MDX
//! writes as themselves (`<br>`, `<kbd>`) stay, other HTML is kept as text,
//! `<https://…>` becomes a link, and indented code is fenced. The result is
//! read as a note before it is handed back; one that does not read without
//! a problem is refused rather than half converted.

use super::comments::Comments;
use crate::flavour::Flavour;
use markdown::{ParseOptions, to_mdast};

/// What could not be converted, with the line it is on, from 1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refused {
    pub line: usize,
    pub reason: String,
}

/// An edit of the source: replace `start..end` with `with`.
pub(super) struct Edit {
    pub(super) start: usize,
    pub(super) end: usize,
    pub(super) with: String,
}

/// The conversion, with how it escapes: backslashes, or character
/// references where a backslash would not hold.
pub struct Convert {
    pub(super) entities: bool,
    pub(super) edits: Vec<Edit>,
    pub(super) kept: Vec<(usize, usize)>,
}

impl Convert {
    /// A `.md` note's text as a `.note`'s, before the outline and links
    /// are compared ([`super::Note::from_markdown`] does that).
    ///
    /// # Errors
    /// The line and reason, when the result would not read as MDX.
    pub fn md_to_mdx(source: &str) -> Result<String, Refused> {
        let md = Flavour::Md.options();
        // Backslashes read best, but a GFM autolink takes a backslash into
        // its address (`http://h:\<port>`), so a note where they do not hold
        // gets character references instead.
        Self::convert(source, &md, false).or_else(|_| Self::convert(source, &md, true))
    }

    fn convert(source: &str, md: &ParseOptions, entities: bool) -> Result<String, Refused> {
        let tree = to_mdast(source, md).map_err(|m| Refused {
            line: m.place.as_ref().map_or(1, |p| match p.as_ref() {
                markdown::message::Place::Position(p) => p.start.line,
                markdown::message::Place::Point(p) => p.line,
            }),
            reason: m.reason.clone(),
        })?;
        let mut c = Convert {
            entities,
            edits: Vec::new(),
            kept: Vec::new(),
        };
        c.walk(&tree, source);
        let out = c.apply(source);
        // Read as a note is read, so a conversion that only parses is not
        // enough: nothing in it may be refused either.
        let parsed = Flavour::Mdx
            .parse(&Comments::strip(&out))
            .map_err(|e| Refused {
                line: match &e {
                    crate::Error::Syntax { place, .. } | crate::Error::TooDeep { place } => {
                        place.line
                    }
                    _ => 1,
                },
                reason: e.to_string(),
            })?;
        if let Some(p) = parsed.problems.first() {
            return Err(Refused {
                line: p.place.line,
                reason: p.message.clone(),
            });
        }
        Ok(out)
    }

    /// The edits, and escapes everywhere they and the kept spans do not
    /// reach.
    fn apply(&mut self, source: &str) -> String {
        self.edits.sort_by_key(|e| e.start);
        self.kept.sort_unstable();
        let bytes = source.as_bytes();
        let mut out = String::with_capacity(source.len() + 16);
        let (mut at, mut next) = (0, 0);
        while at < source.len() {
            if let Some(e) = self.edits.get(next).filter(|e| e.start == at) {
                out.push_str(&e.with);
                at = e.end;
                next += 1;
                continue;
            }
            if let Some(&(_, end)) = self.kept.iter().find(|&&(s, e)| s <= at && at < e) {
                out.push_str(&source[at..end]);
                at = end;
                continue;
            }
            let ch = source[at..].chars().next().unwrap_or(' ');
            self.push_escaped(&mut out, ch, Self::escaped(bytes, at));
            at += ch.len_utf8();
        }
        out
    }

    /// Preceded by an odd number of backslashes.
    fn escaped(bytes: &[u8], at: usize) -> bool {
        let n = bytes[..at]
            .iter()
            .rev()
            .take_while(|&&b| b == b'\\')
            .count();
        n % 2 == 1
    }

    /// Every brace and angle bracket escaped, for text that was HTML.
    pub(super) fn escape_all(&self, text: &str) -> String {
        let mut out = String::with_capacity(text.len() + 8);
        let bytes = text.as_bytes();
        for (i, c) in text.char_indices() {
            self.push_escaped(&mut out, c, Self::escaped(bytes, i));
        }
        out
    }

    /// A character, escaped when MDX would read it as syntax.
    fn push_escaped(&self, out: &mut String, c: char, already: bool) {
        if already || !matches!(c, '{' | '}' | '<') {
            out.push(c);
        } else if self.entities {
            out.push_str(match c {
                '{' => "&#123;",
                '}' => "&#125;",
                _ => "&lt;",
            });
        } else {
            out.push('\\');
            out.push(c);
        }
    }
}
