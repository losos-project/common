//! Lists, GFM tables and footnotes.

use super::{Html, Writer};
use markdown::mdast::{self, AlignKind, Node};

impl<'a> Writer<'a> {
    pub(super) fn list(&mut self, node: &'a Node, l: &'a mdast::List) {
        let tag = if l.ordered { "ol" } else { "ul" };
        let mut attrs = Vec::new();
        if let Some(start) = l.start.filter(|s| l.ordered && *s != 1) {
            attrs.push(("start", start.to_string()));
        }
        let tasks = l
            .children
            .iter()
            .any(|c| matches!(c, Node::ListItem(i) if i.checked.is_some()));
        if tasks {
            attrs.push(("class", "contains-task-list".to_string()));
        }
        self.open(tag, node, &attrs);
        let was = self.tight;
        for item in &l.children {
            let spread = l.spread || matches!(item, Node::ListItem(i) if i.spread);
            self.tight = !spread;
            self.node(item);
        }
        self.tight = was;
        self.close(tag);
    }

    pub(super) fn list_item(&mut self, node: &'a Node, i: &'a mdast::ListItem) {
        match i.checked {
            Some(checked) => {
                self.open("li", node, &[("class", "task-list-item".to_string())]);
                // A glyph rather than an <input>: no document may put a
                // form field on a page, and the glyph survives Pandoc.
                self.raw(if checked {
                    "<span class=\"task-box\" data-checked=\"true\">\u{2611}</span> "
                } else {
                    "<span class=\"task-box\" data-checked=\"false\">\u{2610}</span> "
                });
            }
            None => self.open("li", node, &[]),
        }
        let tight = self.tight;
        for (n, c) in i.children.iter().enumerate() {
            if tight && n > 0 {
                self.raw("\n");
            }
            // Only the item's own paragraphs lose their <p>.
            self.tight = tight && matches!(c, Node::Paragraph(_));
            self.node(c);
        }
        self.tight = tight;
        self.close("li");
    }

    pub(super) fn table(&mut self, node: &'a Node, t: &'a mdast::Table) {
        self.open("table", node, &[]);
        for (r, row) in t.children.iter().enumerate() {
            if r == 0 {
                self.raw("<thead>");
            } else if r == 1 {
                self.raw("<tbody>");
            }
            self.raw("<tr>");
            let cell = if r == 0 { "th" } else { "td" };
            for (c, content) in row.children().into_iter().flatten().enumerate() {
                let align = match t.align.get(c) {
                    Some(AlignKind::Left) => Some("left"),
                    Some(AlignKind::Right) => Some("right"),
                    Some(AlignKind::Center) => Some("center"),
                    _ => None,
                };
                match align {
                    Some(a) => self.raw(&format!("<{cell} align=\"{a}\">")),
                    None => self.raw(&format!("<{cell}>")),
                }
                self.children(content);
                self.close(cell);
            }
            self.raw("</tr>");
            if r == 0 {
                self.raw("</thead>");
            }
        }
        if t.children.len() > 1 {
            self.raw("</tbody>");
        }
        self.close("table");
    }

    pub(super) fn footnote_reference(&mut self, f: &mdast::FootnoteReference) {
        if self.footnotes.iter().any(|(id, _)| *id == f.identifier) {
            let next = self.footnote_numbers.len() + 1;
            let n = *self
                .footnote_numbers
                .entry(f.identifier.clone())
                .or_insert(next);
            let id = Html::slug(&f.identifier);
            self.raw(&format!(
                "<sup><a href=\"#fn-{id}\" id=\"fnref-{id}\" class=\"footnote-ref\">{n}</a></sup>"
            ));
        } else {
            self.text(&format!(
                "[^{}]",
                f.label.as_deref().unwrap_or(&f.identifier)
            ));
        }
    }

    /// The footnotes the text referred to, in the order it did.
    pub(crate) fn footnote_section(&mut self) {
        if self.footnote_numbers.is_empty() {
            return;
        }
        let mut used: Vec<(usize, &'a mdast::FootnoteDefinition)> = self
            .footnotes
            .iter()
            .filter_map(|(id, f)| self.footnote_numbers.get(id).map(|n| (*n, *f)))
            .collect();
        used.sort_by_key(|(n, _)| *n);
        self.raw("<section class=\"footnotes\"><ol>");
        for (_, f) in used {
            let id = Html::slug(&f.identifier);
            self.raw(&format!("<li id=\"fn-{id}\">"));
            let was = self.tight;
            self.tight = false;
            for c in &f.children {
                self.node(c);
            }
            self.tight = was;
            self.raw(&format!(
                " <a href=\"#fnref-{id}\" class=\"footnote-backref\">\u{21a9}</a></li>"
            ));
        }
        self.raw("</ol></section>");
    }
}
