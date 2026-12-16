//! Text as HTML, and what the writer asks of a node and a URL.

use crate::outcome::Place;
use markdown::mdast::{AttributeContent, AttributeValue, Node};

/// Text written into HTML.
pub(crate) struct Html;

impl Html {
    /// Text for HTML, inside an element or a quoted attribute.
    pub(crate) fn escape(text: &str) -> String {
        let mut s = String::with_capacity(text.len());
        for c in text.chars() {
            match c {
                '&' => s.push_str("&amp;"),
                '<' => s.push_str("&lt;"),
                '>' => s.push_str("&gt;"),
                '"' => s.push_str("&quot;"),
                '\'' => s.push_str("&#39;"),
                _ => s.push(c),
            }
        }
        s
    }

    /// A heading's id, the way GitHub and Obsidian make one: lower case,
    /// words joined by `-`, punctuation dropped.
    pub(crate) fn slug(text: &str) -> String {
        let mut s = String::new();
        for c in text.trim().chars() {
            if c.is_alphanumeric() || c == '_' || c == '-' {
                s.extend(c.to_lowercase());
            } else if c.is_whitespace() {
                s.push('-');
            }
        }
        s
    }

    /// Whether a URL leaves the machine: http, https or mailto.
    pub(crate) fn external(url: &str) -> bool {
        let lower = url.to_ascii_lowercase();
        lower.starts_with("http://")
            || lower.starts_with("https://")
            || lower.starts_with("mailto:")
    }

    /// Whether a URL names a scheme (`x:` before any `/`, `?` or `#`).
    pub(crate) fn has_scheme(url: &str) -> bool {
        match url.find(':') {
            Some(i) => !url[..i].contains(['/', '?', '#']),
            None => false,
        }
    }

    /// Whether a path names a document rather than a file.
    pub(crate) fn is_note(path: &str) -> bool {
        let lower = path.to_ascii_lowercase();
        [".md", ".mdx", ".note", ".paper", ".slides", ".tmplt"]
            .iter()
            .any(|e| lower.ends_with(e))
    }
}

/// What the writer reads off a node.
pub(crate) struct Tree;

impl Tree {
    /// The text of a node and everything under it.
    pub(crate) fn plain_text(node: &Node) -> String {
        match node {
            Node::Text(t) => t.value.clone(),
            Node::InlineCode(c) => c.value.clone(),
            Node::InlineMath(m) => m.value.clone(),
            Node::Image(i) => i.alt.clone(),
            _ => node
                .children()
                .map(|c| c.iter().map(Self::plain_text).collect())
                .unwrap_or_default(),
        }
    }

    /// A JSX element's name.
    pub(crate) fn jsx_name(node: &Node) -> Option<&str> {
        match node {
            Node::MdxJsxFlowElement(e) => e.name.as_deref(),
            Node::MdxJsxTextElement(e) => e.name.as_deref(),
            _ => None,
        }
    }

    /// A JSX element's attributes.
    pub(crate) fn jsx_attributes(node: &Node) -> Option<&Vec<AttributeContent>> {
        match node {
            Node::MdxJsxFlowElement(e) => Some(&e.attributes),
            Node::MdxJsxTextElement(e) => Some(&e.attributes),
            _ => None,
        }
    }

    /// A string attribute of a JSX element, as written; a bare one is "".
    pub(crate) fn attr(node: &Node, name: &str) -> Option<String> {
        Self::jsx_attributes(node)?.iter().find_map(|a| match a {
            AttributeContent::Property(p) if p.name == name => match &p.value {
                Some(AttributeValue::Literal(v)) => Some(v.clone()),
                None => Some(String::new()),
                _ => None,
            },
            _ => None,
        })
    }

    /// Where a node starts.
    pub(crate) fn place(node: &Node) -> Place {
        Place::of(node.position())
    }
}
