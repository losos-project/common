//! The components with more to them than a class: callouts, details,
//! tabs, links drawn as embeds and buttons, letter parts, cells, comments
//! and dates.

use super::props::Props;
use super::{Tree, Writer};
use markdown::mdast::Node;

impl<'a> Writer<'a> {
    pub(super) fn callout(&mut self, node: &'a Node, props: &Props) {
        let kind = props.get("type").cloned().unwrap_or_else(|| "note".into());
        self.open(
            "aside",
            node,
            &[
                ("class", format!("callout callout-{kind}")),
                ("data-callout", kind.clone()),
            ],
        );
        if let Some(title) = props.get("title") {
            self.raw("<p class=\"callout-title\">");
            self.text(title);
            self.raw("</p>");
        }
        self.blocks(node);
        self.close("aside");
    }

    pub(super) fn details(&mut self, node: &'a Node, props: &Props) {
        let mut attrs = vec![("class", "mdx-details".to_string())];
        if props.contains_key("open") {
            attrs.push(("open", String::new()));
        }
        self.open("details", node, &attrs);
        self.raw("<summary>");
        self.text(props.get("summary").map_or("Details", String::as_str));
        self.raw("</summary>");
        self.blocks(node);
        self.close("details");
    }

    pub(super) fn tab(&mut self, node: &'a Node, label: &str) {
        self.open(
            "section",
            node,
            &[
                ("class", "mdx-tab".into()),
                ("data-label", label.to_string()),
            ],
        );
        self.raw("<p class=\"mdx-tab-label\"><strong>");
        self.text(label);
        self.raw("</strong></p>");
        self.blocks(node);
        self.close("section");
    }

    pub(super) fn embed(&mut self, node: &'a Node, props: &Props, flow: bool) {
        let target = props.get("href").cloned().unwrap_or_default();
        let href = self.href(node, &target, false);
        if flow {
            self.raw("<p>");
        }
        self.open("a", node, &[("class", "mdx-embed".into()), ("href", href)]);
        match props.get("title") {
            Some(t) => self.text(t),
            None if node.children().is_some_and(|c| !c.is_empty()) => self.children(node),
            None => self.text(&target),
        }
        self.close("a");
        if flow {
            self.raw("</p>");
        }
    }

    /// A link drawn as `LosOS`'s button: plain HTML, no script behind it.
    /// The page swaps the classes for its own button's.
    pub(super) fn button(&mut self, node: &'a Node, props: &Props, flow: bool) {
        let target = props.get("href").cloned().unwrap_or_default();
        let href = self.href(node, &target, false);
        let variant = props.get("variant").map_or("primary", String::as_str);
        let size = props.get("size").map_or("md", String::as_str);
        if flow {
            self.raw("<p>");
        }
        let class = format!("mdx-button mdx-button-{variant} mdx-button-{size}");
        self.open("a", node, &[("class", class), ("href", href)]);
        let label = Tree::plain_text(node);
        let label = label.trim();
        self.text(if label.is_empty() { &target } else { label });
        self.close("a");
        if flow {
            self.raw("</p>");
        }
    }

    /// A block a letter template places on the first page (the address
    /// window, the info block); the template's front matter says where.
    pub(super) fn letter_part(&mut self, node: &'a Node, part: &str) {
        self.open(
            "div",
            node,
            &[
                ("class", format!("letter-part letter-{part}")),
                ("data-letter-part", part.to_string()),
            ],
        );
        self.blocks(node);
        self.close("div");
    }

    pub(super) fn cell(&mut self, node: &'a Node, props: &Props) {
        let tag = if self.header_row { "th" } else { "td" };
        let mut attrs = Vec::new();
        for (k, a) in [
            ("colSpan", "colspan"),
            ("rowSpan", "rowspan"),
            ("align", "align"),
        ] {
            if let Some(v) = props.get(k) {
                attrs.push((a, v.clone()));
            }
        }
        self.open(tag, node, &attrs);
        self.blocks(node);
        self.close(tag);
    }

    pub(super) fn comment(&mut self, node: &'a Node, props: &Props, flow: bool) {
        let mut attrs = vec![
            ("class", "mdx-comment".to_string()),
            (
                "data-comment",
                props.get("text").cloned().unwrap_or_default(),
            ),
        ];
        for (k, a) in [
            ("id", "data-comment-id"),
            ("author", "data-author"),
            ("date", "data-date"),
        ] {
            if let Some(v) = props.get(k) {
                attrs.push((a, v.clone()));
            }
        }
        let tag = if flow { "div" } else { "span" };
        self.open(tag, node, &attrs);
        self.children(node);
        self.close(tag);
    }

    pub(super) fn date(&mut self, node: &'a Node, props: &Props) {
        let value = props.get("value").cloned().unwrap_or_default();
        let mut attrs = vec![
            ("class", "mdx-date".to_string()),
            ("datetime", value.clone()),
        ];
        if let Some(f) = props.get("format") {
            attrs.push(("data-format", f.clone()));
        }
        self.open("time", node, &attrs);
        let long = props.get("format").is_some_and(|f| f == "long");
        self.text(&self.lang.format_date(&value, long));
        self.close("time");
    }
}
