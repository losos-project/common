//! What the conversion changes, found in the Markdown tree: indented code
//! to fence, HTML to keep, comment or escape, autolinks to rewrite, and
//! code, maths and front matter to leave alone.

use super::convert::{Convert, Edit};
use crate::mdast::Node;

impl Convert {
    fn span(node: &Node) -> Option<(usize, usize)> {
        node.position().map(|p| (p.start.offset, p.end.offset))
    }

    pub(super) fn walk(&mut self, node: &Node, source: &str) {
        match node {
            // Code, maths and front matter say what they say.
            Node::InlineCode(_)
            | Node::InlineMath(_)
            | Node::Math(_)
            | Node::Yaml(_)
            | Node::Toml(_) => {
                if let Some(s) = Self::span(node) {
                    self.kept.push(s);
                }
                return;
            }
            Node::Code(code) => {
                if let Some((start, end)) = Self::span(node) {
                    self.code(source, start, end, &code.value);
                }
                return;
            }
            Node::Html(html) => {
                if let Some((start, end)) = Self::span(node) {
                    self.html(source, start, end, html.value.trim());
                }
                return;
            }
            Node::Link(link) => {
                if let Some((start, end)) = Self::span(node)
                    && source[start..].starts_with('<')
                {
                    // <https://…> and <someone@example.com>. The text is
                    // escaped so it is not an autolink of its own inside.
                    let shown = source[start + 1..end - 1]
                        .replacen("://", "\\://", 1)
                        .replace('@', "\\@");
                    let with = format!(
                        "[{}]({})",
                        self.escape_all(&shown),
                        link.url.replace(' ', "%20").replace(')', "%29")
                    );
                    self.edits.push(Edit { start, end, with });
                    return;
                }
            }
            _ => {}
        }
        if let Some(children) = node.children() {
            for c in children {
                self.walk(c, source);
            }
        }
    }

    /// Fenced code kept; indented code fenced, the container's prefix on
    /// its first line (`> `, a list's indent) before every line.
    fn code(&mut self, source: &str, start: usize, end: usize, value: &str) {
        let raw = &source[start..end];
        if raw.starts_with("```") || raw.starts_with("~~~") {
            self.kept.push((start, end));
            return;
        }
        let line_start = source[..start].rfind('\n').map_or(0, |i| i + 1);
        let prefix: String = source[line_start..start]
            .chars()
            .map(|c| {
                if c == '>' || c == ' ' || c == '\t' {
                    c
                } else {
                    ' '
                }
            })
            .collect();
        let fence = "`".repeat(Self::longest_run(value, '`').max(2) + 1);
        let mut with = format!("{fence}\n");
        for l in value.split('\n') {
            with.push_str(&prefix);
            with.push_str(l);
            with.push('\n');
        }
        with.push_str(&prefix);
        with.push_str(&fence);
        self.edits.push(Edit { start, end, with });
    }

    fn html(&mut self, source: &str, start: usize, end: usize, v: &str) {
        let with = if let Some(inner) = v.strip_prefix("<!--").and_then(|r| r.strip_suffix("-->")) {
            format!("%%{}%%", inner.replace("%%", "% %"))
        } else if let Some(tag) = (!self.entities).then(|| Self::plain_element(v)).flatten() {
            // <br>, <kbd>…</kbd>: elements MDX keeps as themselves.
            tag
        } else {
            self.escape_all(&source[start..end])
        };
        self.edits.push(Edit { start, end, with });
    }

    /// A lone tag of an element MDX writes as itself, as MDX spells it, or
    /// None. An unmatched one fails the MDX parse, and the second try then
    /// writes all HTML as text.
    fn plain_element(html: &str) -> Option<String> {
        let inner = html.strip_prefix('<')?.strip_suffix('>')?;
        let (close, inner) = match inner.strip_prefix('/') {
            Some(rest) => (true, rest),
            None => (false, inner),
        };
        let name = inner.trim_end_matches('/').trim().to_ascii_lowercase();
        let known = ["br", "kbd", "mark", "sub", "sup", "u", "s", "small"];
        if !known.contains(&name.as_str()) {
            return None;
        }
        Some(match (close, name.as_str()) {
            (false, "br") => "<br />".to_owned(),
            (true, "br") => return None,
            (false, _) => format!("<{name}>"),
            (true, _) => format!("</{name}>"),
        })
    }

    fn longest_run(text: &str, c: char) -> usize {
        let mut best = 0;
        let mut run = 0;
        for ch in text.chars() {
            if ch == c {
                run += 1;
                best = best.max(run);
            } else {
                run = 0;
            }
        }
        best
    }
}
