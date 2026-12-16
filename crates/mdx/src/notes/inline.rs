//! Inside a run of phrasing: wikilinks, embeds, tags and line breaks, then
//! highlights (`highlight.rs`).

use super::build::Build;
use super::link::LinkParts;
use crate::render::Reserved;
use markdown::mdast::{Break, Node};

/// The inline half of the pass.
pub(super) enum Inline {}

impl Inline {
    /// Wikilinks, embeds, tags, line breaks and highlights in a run of
    /// phrasing.
    pub(super) fn run(children: Vec<Node>) -> Vec<Node> {
        let merged = Self::merge_text(children);
        let mut out = Vec::with_capacity(merged.len());
        // The character before a text node, for a tag's left edge: a
        // non-text node counts as a letter.
        let mut before: char = ' ';
        for n in merged {
            match n {
                Node::Text(t) => {
                    let last = t.value.chars().last();
                    Self::split_text(&t.value, before, &mut out);
                    before = last.unwrap_or(before);
                }
                Node::Break(_) => {
                    before = ' ';
                    out.push(n);
                }
                other => {
                    before = 'a';
                    out.push(other);
                }
            }
        }
        Self::highlights(Self::merge_text(out))
    }

    /// Neighbouring text nodes as one.
    pub(super) fn merge_text(children: Vec<Node>) -> Vec<Node> {
        let mut out: Vec<Node> = Vec::with_capacity(children.len());
        for n in children {
            if let (Node::Text(t), Some(Node::Text(prev))) = (&n, out.last_mut()) {
                prev.value.push_str(&t.value);
                prev.position = None;
                continue;
            }
            out.push(n);
        }
        out
    }

    pub(super) fn push_text(out: &mut Vec<Node>, text: &str) {
        if !text.is_empty() {
            out.push(Build::text(text));
        }
    }

    /// One text node into text, links, embeds, tags and breaks.
    fn split_text(text: &str, mut before: char, out: &mut Vec<Node>) {
        let mut plain_from = 0;
        let mut i = 0;
        let bytes = text.as_bytes();
        while i < bytes.len() {
            let c = bytes[i];
            // [[link]] and ![[embed]]
            if let Some((node, end)) = Self::link_at(text, i) {
                Self::push_text(out, &text[plain_from..i]);
                out.push(node);
                i = end;
                plain_from = i;
                before = ']';
                continue;
            }
            // A line break: kept, as Obsidian keeps it.
            if c == b'\n' {
                Self::push_text(out, &text[plain_from..i]);
                out.push(Node::Break(Break { position: None }));
                i += 1;
                plain_from = i;
                before = ' ';
                continue;
            }
            // #tag
            if c == b'#'
                && (before.is_whitespace() || "([{,;".contains(before))
                && let Some(len) = Self::tag_len(&text[i + 1..])
            {
                Self::push_text(out, &text[plain_from..i]);
                let tag = &text[i + 1..i + 1 + len];
                let shown = Build::text(&format!("#{tag}"));
                out.push(Build::inline(
                    Reserved::Tag,
                    vec![Build::attr("tag", tag)],
                    vec![shown],
                ));
                i += 1 + len;
                plain_from = i;
                before = 'a';
                continue;
            }
            let ch = text[i..].chars().next().unwrap_or(' ');
            before = ch;
            i += ch.len_utf8();
        }
        Self::push_text(out, &text[plain_from..]);
    }

    /// A `[[link]]` or `![[embed]]` starting at byte `i`, and where it ends.
    fn link_at(text: &str, i: usize) -> Option<(Node, usize)> {
        let bytes = text.as_bytes();
        let c = bytes[i];
        if !(c == b'[' || (c == b'!' && bytes.get(i + 1) == Some(&b'['))) {
            return None;
        }
        let embed = c == b'!';
        let open = if embed { i + 1 } else { i };
        if bytes.get(open + 1) != Some(&b'[') {
            return None;
        }
        let len = text[open + 2..].find("]]")?;
        let inner = &text[open + 2..open + 2 + len];
        if inner.contains('\n') || inner.trim().is_empty() || inner.contains("[[") {
            return None;
        }
        // A link's children are the text it shows, for the outline and
        // heading ids; draw.rs writes its own.
        let (name, kids) = if embed {
            (Reserved::Embed, vec![])
        } else {
            let shown = LinkParts::parse(inner).shown();
            (Reserved::Wikilink, vec![Build::text(&shown)])
        };
        let node = Build::inline(name, vec![Build::attr("link", inner)], kids);
        Some((node, open + 2 + len + 2))
    }

    /// A tag's length after the `#`: letters, digits, `_`, `-` and `/`,
    /// not only digits.
    fn tag_len(rest: &str) -> Option<usize> {
        let mut len = 0;
        let mut word = false;
        for c in rest.chars() {
            if c.is_alphabetic() || c == '_' || c == '-' || c == '/' {
                word = true;
            } else if !c.is_numeric() {
                break;
            }
            len += c.len_utf8();
        }
        (len > 0 && word).then_some(len)
    }
}
