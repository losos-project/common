//! Paragraphs, headings, code, links and pictures as HTML.

use super::{Html, Tree, Writer};
use crate::outcome::Heading;
use markdown::mdast::Node;

impl<'a> Writer<'a> {
    pub(super) fn paragraph(&mut self, node: &'a Node) {
        if self.tight || Self::only_blocks(node) {
            self.children(node);
        } else {
            self.open("p", node, &[]);
            self.children(node);
            self.close("p");
        }
    }

    pub(super) fn heading(&mut self, node: &'a Node, depth: u8) {
        let text = Tree::plain_text(node);
        let base = Html::slug(&text);
        let n = self.slugs.entry(base.clone()).or_insert(0);
        let id = if *n == 0 {
            base.clone()
        } else {
            format!("{base}-{n}")
        };
        *n += 1;
        self.headings.push(Heading {
            level: depth,
            text,
            id: id.clone(),
            line: node.position().map_or(0, |p| p.start.line - 1),
        });
        let tag = format!("h{}", depth.clamp(1, 6));
        self.open(&tag, node, &[("id", id)]);
        self.children(node);
        self.close(&tag);
    }

    pub(super) fn code(&mut self, node: &'a Node, lang: Option<&str>, value: &str) {
        self.open("pre", node, &[]);
        let lang = lang
            .map(|l| {
                l.chars()
                    .filter(|ch| ch.is_ascii_alphanumeric() || "+#_.-".contains(*ch))
                    .collect::<String>()
            })
            .filter(|l| !l.is_empty());
        match lang {
            Some(l) => self.raw(&format!(
                "<code class=\"language-{}\">",
                l.to_ascii_lowercase()
            )),
            None => self.raw("<code>"),
        }
        self.text(value);
        self.raw("</code></pre>");
    }

    /// A link, its target through [`Writer::href`].
    pub(super) fn anchor(&mut self, node: &'a Node, url: &str, title: Option<String>) {
        let href = self.href(node, url, false);
        let mut attrs = vec![("href", href)];
        if let Some(t) = title {
            attrs.push(("title", t));
        }
        self.open("a", node, &attrs);
        self.children(node);
        self.close("a");
    }

    pub(crate) fn wrap(&mut self, tag: &str, node: &'a Node) {
        self.raw(&format!("<{tag}>"));
        self.children(node);
        self.close(tag);
    }

    /// A container's block children, never tight.
    pub(crate) fn blocks(&mut self, node: &'a Node) {
        let was = self.tight;
        self.tight = false;
        self.children(node);
        self.tight = was;
    }

    pub(crate) fn image(&mut self, src: &str, alt: &str, title: Option<&str>) {
        let mut s = format!(
            "<img src=\"{}\" alt=\"{}\"",
            Html::escape(src),
            Html::escape(alt)
        );
        if let Some(t) = title {
            s.push_str(" title=\"");
            s.push_str(&Html::escape(t));
            s.push('"');
        }
        s.push('>');
        self.raw(&s);
    }
}
