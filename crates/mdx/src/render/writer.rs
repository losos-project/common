//! What a [`super::Hook`] may do with the [`Writer`], and the pieces every
//! element is written with: tags, links, problems.

use super::{Html, Tree, Writer};
use crate::math::Equation;
use crate::outcome::{Link, Problem};
use crate::parsed::Resolver;
use markdown::mdast::Node;
use std::fmt::Write as _;

impl<'a> Writer<'a> {
    /// The resolver the caller passed.
    #[must_use]
    pub fn resolver(&self) -> &'a dyn Resolver {
        self.resolver
    }

    /// Writes HTML as it is. The allowlist still runs over all of it.
    pub fn raw(&mut self, html: &str) {
        self.out.push_str(html);
    }

    /// Writes text, escaped.
    pub fn text(&mut self, text: &str) {
        self.out.push_str(&Html::escape(text));
    }

    /// Writes a node's children.
    pub fn children(&mut self, node: &'a Node) {
        if let Some(children) = node.children() {
            for c in children {
                self.node(c);
            }
        }
    }

    /// Records a link or embed for the result's `links`.
    pub fn link_found(&mut self, target: &str, embed: bool) {
        self.links.push(Link {
            target: target.to_string(),
            embed,
            external: Html::external(target),
        });
    }

    /// An equation as `MathML`, drawn by the browser with no script. One
    /// math-core cannot read stays `TeX`, as text: a typo in an equation is
    /// not a refusal, and an export still goes through.
    pub fn math(&mut self, tex: &str, block: bool) {
        if let Ok(m) = Equation::mathml(tex, block) {
            self.raw(&m);
            return;
        }
        if block {
            self.raw("<pre><code class=\"language-math math-display\">");
        } else {
            self.raw("<code class=\"language-math math-inline\">");
        }
        self.text(tex);
        self.raw(if block { "</code></pre>" } else { "</code>" });
    }

    /// Records a problem at a node.
    pub fn problem(&mut self, node: &Node, message: impl Into<String>) {
        self.problems.push(Problem {
            place: Tree::place(node),
            message: message.into(),
        });
    }

    /// A string attribute of a JSX element, as written.
    #[must_use]
    pub fn attr(node: &Node, name: &str) -> Option<String> {
        Tree::attr(node, name)
    }

    /// Opens a tag with the attributes a pass added for `node`.
    pub(crate) fn open(&mut self, tag: &str, node: &Node, attrs: &[(&str, String)]) {
        self.out.push('<');
        self.out.push_str(tag);
        let mut class: Vec<String> = Vec::new();
        for (k, v) in attrs {
            if *k == "class" {
                class.push(v.clone());
            } else {
                let _ = write!(self.out, " {k}=\"{}\"", Html::escape(v));
            }
        }
        let start = node.position().map(|p| p.start.offset);
        if let Some(extra) = start.and_then(|s| self.attributes.get(&(s, tag.to_string()))) {
            for (k, v) in extra {
                if k == "class" {
                    class.push(v.clone());
                } else if k == "id"
                    || k.starts_with("data-")
                        && k.len() > 5
                        && k[5..].bytes().all(|b| b.is_ascii_lowercase() || b == b'-')
                {
                    let _ = write!(self.out, " {k}=\"{}\"", Html::escape(v));
                }
            }
        }
        if !class.is_empty() {
            let _ = write!(self.out, " class=\"{}\"", Html::escape(&class.join(" ")));
        }
        self.out.push('>');
    }

    pub(crate) fn close(&mut self, tag: &str) {
        let _ = write!(self.out, "</{tag}>");
    }

    /// Where a link goes: a scheme or `#` as written, a note through the
    /// resolver, anything else as a file. A scheme other than http, https
    /// or mailto is a problem; the allowlist drops the URL either way.
    pub(crate) fn href(&mut self, node: &Node, url: &str, embed: bool) -> String {
        self.link_found(url, embed);
        if Html::has_scheme(url.trim()) && !Html::external(url.trim()) {
            self.problem(node, format!("{url} is not a link a page may follow"));
            // Not left to the allowlist: a data-* attribute is not a URL to
            // it, and a page reads <Chart>'s source from one.
            return "#".to_string();
        }
        if url.starts_with('#') || Html::has_scheme(url) {
            return url.to_string();
        }
        let (path, sub) = url.split_once('#').unwrap_or((url, ""));
        if !embed && Html::is_note(path) {
            if let Some(p) = self.resolver.note(path) {
                return self.resolver.href(&p, sub);
            }
            return url.to_string();
        }
        self.resolver.file(path).unwrap_or_else(|| url.to_string())
    }

    /// Definitions and footnotes, gathered before writing, since a
    /// reference may come before what it names.
    pub(crate) fn collect(&mut self, node: &'a Node) {
        match node {
            Node::Definition(d) => {
                self.definitions
                    .entry(d.identifier.to_lowercase())
                    .or_insert((d.url.clone(), d.title.clone()));
            }
            Node::FootnoteDefinition(f)
                if !self.footnotes.iter().any(|(id, _)| *id == f.identifier) =>
            {
                self.footnotes.push((f.identifier.clone(), f));
            }
            _ => {}
        }
        if let Some(children) = node.children() {
            for c in children {
                self.collect(c);
            }
        }
    }
}
