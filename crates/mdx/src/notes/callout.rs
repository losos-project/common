//! `> [!type]± Title`: a quote as a callout, and the titles of the kinds
//! Obsidian knows.

use super::build::Build;
use super::inline::Inline;
use super::pass::Pass;
use crate::render::Reserved;
use markdown::mdast::{Node, Paragraph};

impl Pass<'_> {
    /// The blockquote as a callout, or None when it is not one.
    pub(super) fn callout(quote: &Node) -> Option<Node> {
        let Node::Blockquote(q) = quote else {
            return None;
        };
        let Some(Node::Paragraph(p)) = q.children.first() else {
            return None;
        };
        let Some(Node::Text(first)) = p.children.first() else {
            return None;
        };
        let line_end = first.value.find('\n').unwrap_or(first.value.len());
        let (kind, fold, title_text) = Self::callout_marker(&first.value[..line_end])?;
        let (title, rest) = Self::split_title(p, title_text, line_end);
        let mut children = vec![Build::flow(
            Reserved::CalloutTitle,
            vec![],
            Inline::run(title),
            None,
        )];
        if !rest.is_empty() {
            children.push(Node::Paragraph(Paragraph {
                children: rest,
                position: p.position.clone(),
            }));
        }
        children.extend(q.children.iter().skip(1).cloned());
        let mut attrs = vec![Build::attr("kind", &kind)];
        if !fold.is_empty() {
            attrs.push(Build::attr("fold", fold));
        }
        Some(Build::flow(
            Reserved::Callout,
            attrs,
            children,
            q.position.clone(),
        ))
    }

    /// The title: the rest of the marker line, with whatever inline nodes
    /// follow on that line when the text node ends before the line does;
    /// and the rest of the first paragraph.
    fn split_title(p: &Paragraph, title_text: &str, line_end: usize) -> (Vec<Node>, Vec<Node>) {
        let Some(Node::Text(first)) = p.children.first() else {
            return (Vec::new(), Vec::new());
        };
        let mut title: Vec<Node> = Vec::new();
        let mut rest: Vec<Node> = Vec::new();
        let mut in_title = true;
        if !title_text.is_empty() {
            title.push(Build::text(title_text));
        }
        if line_end < first.value.len() {
            in_title = false;
            let after = &first.value[line_end + 1..];
            if !after.is_empty() {
                rest.push(Build::text(after));
            }
        }
        for n in p.children.iter().skip(1) {
            if !in_title {
                rest.push(n.clone());
                continue;
            }
            if let Node::Text(t) = n
                && let Some(at) = t.value.find('\n')
            {
                if at > 0 {
                    title.push(Build::text(&t.value[..at]));
                }
                let after = &t.value[at + 1..];
                if !after.is_empty() {
                    rest.push(Build::text(after));
                }
                in_title = false;
                continue;
            }
            if let Node::Break(_) = n {
                in_title = false;
                continue;
            }
            title.push(n.clone());
        }
        if let Some(Node::Text(t)) = title.last_mut() {
            t.value = t.value.trim_end().to_owned();
            if t.value.is_empty() {
                title.pop();
            }
        }
        (title, rest)
    }

    /// `[!type]±` and the title after it.
    fn callout_marker(line: &str) -> Option<(String, &str, &str)> {
        let rest = line.strip_prefix("[!")?;
        let close = rest.find(']')?;
        let kind = &rest[..close];
        if kind.is_empty()
            || !kind
                .chars()
                .all(|c| c.is_alphanumeric() || c == '_' || c == '-')
        {
            return None;
        }
        let mut after = &rest[close + 1..];
        let fold = if after.starts_with('+') || after.starts_with('-') {
            let f = &after[..1];
            after = &after[1..];
            f
        } else {
            ""
        };
        Some((kind.to_lowercase(), fold, after.trim_start()))
    }

    /// Obsidian's names for the kinds, for a callout without a title.
    pub(super) fn callout_title(kind: &str) -> String {
        let known = match kind {
            "note" => "Note",
            "abstract" => "Abstract",
            "summary" => "Summary",
            "tldr" => "TL;DR",
            "info" => "Info",
            "todo" => "To do",
            "tip" => "Tip",
            "hint" => "Hint",
            "important" => "Important",
            "success" => "Success",
            "check" => "Check",
            "done" => "Done",
            "question" => "Question",
            "help" => "Help",
            "faq" => "FAQ",
            "warning" => "Warning",
            "caution" => "Caution",
            "attention" => "Attention",
            "failure" => "Failure",
            "fail" => "Fail",
            "missing" => "Missing",
            "danger" => "Danger",
            "error" => "Error",
            "bug" => "Bug",
            "example" => "Example",
            "quote" => "Quote",
            "cite" => "Cite",
            _ => "",
        };
        if !known.is_empty() {
            return known.to_owned();
        }
        let mut c = kind.chars();
        match c.next() {
            Some(f) => f.to_uppercase().chain(c).collect(),
            None => String::new(),
        }
    }
}
