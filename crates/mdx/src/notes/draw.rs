//! The HTML for what the pass found. The classes and data attributes are
//! the ones a Notes page's stylesheet and script read; the page turns a
//! `.task-box` into a checkbox and a `.embed-media` into a player, since no
//! document may write a form field or a media element.

use super::build::Build;
use super::link::LinkParts;
use super::pass::Pass;
use crate::mdast::{AttributeContent, Node};
use crate::render::{Hook, Html, Reserved, Writer};

/// The hook that draws a note's reserved elements.
pub(super) struct Draw;

impl Draw {
    /// ` k="v"` for each pair, escaped.
    pub(super) fn attrs(pairs: &[(&str, &str)]) -> String {
        let mut out = String::new();
        for (k, v) in pairs {
            out.push(' ');
            out.push_str(k);
            out.push_str("=\"");
            out.push_str(&Html::escape(v));
            out.push('"');
        }
        out
    }

    fn children_of(node: &Node) -> &[Node] {
        node.children().map(Vec::as_slice).unwrap_or_default()
    }

    fn attributes_of(node: &Node) -> &[AttributeContent] {
        match node {
            Node::MdxJsxFlowElement(e) => &e.attributes,
            Node::MdxJsxTextElement(e) => &e.attributes,
            _ => &[],
        }
    }

    fn tag(w: &mut Writer<'_>, tag: &str) {
        let href = format!("#tag/{tag}");
        w.raw(&format!(
            "<a class=\"tag\"{}>#",
            Self::attrs(&[("href", &href), ("data-tag", tag)])
        ));
        w.text(tag);
        w.raw("</a>");
    }

    fn task(w: &mut Writer<'_>, mark: &str, line: &str) {
        let done = mark != " ";
        w.raw(&format!(
            "<span class=\"task-box\"{}>{}</span> ",
            Self::attrs(&[("data-task", mark), ("data-line", line)]),
            if done { "\u{2611}" } else { "\u{2610}" }
        ));
    }

    fn callout<'a>(w: &mut Writer<'a>, node: &'a Node, kind: &str, fold: &str, id: Option<&str>) {
        let kids = Self::children_of(node);
        let mut pairs = vec![("data-callout", kind)];
        if let Some(id) = id {
            pairs.push(("id", id));
        }
        let class = format!("callout callout-{kind}");
        let (outer, head) = if fold.is_empty() {
            ("aside", "p")
        } else {
            ("details", "summary")
        };
        w.raw(&format!(
            "<{outer} class=\"{}\"{}{}><{head} class=\"callout-title\"><span class=\"callout-icon\"></span><span class=\"callout-title-inner\">",
            Html::escape(&class),
            Self::attrs(&pairs),
            if fold == "+" { " open" } else { "" }
        ));
        match kids.first() {
            Some(title) if !Self::children_of(title).is_empty() => w.children(title),
            _ => w.text(&Pass::callout_title(kind)),
        }
        w.raw(&format!("</span></{head}><div class=\"callout-content\">"));
        for child in kids.iter().skip(1) {
            w.node(child);
        }
        w.raw(&format!("</div></{outer}>"));
    }
}

impl Hook for Draw {
    fn element<'a>(&self, w: &mut Writer<'a>, name: &str, node: &'a Node) -> bool {
        let a = Self::attributes_of(node);
        let get = |k: &str| Build::attr_of(a, k).unwrap_or_default().to_owned();
        match Reserved::named(name) {
            Some(Reserved::Wikilink) => Self::wikilink(w, &LinkParts::parse(&get("link"))),
            Some(Reserved::Embed) => Self::embed(w, &LinkParts::parse(&get("link"))),
            Some(Reserved::Tag) => Self::tag(w, &get("tag")),
            Some(Reserved::Mark) => {
                w.raw("<mark>");
                w.children(node);
                w.raw("</mark>");
            }
            Some(Reserved::Task) => Self::task(w, &get("mark"), &get("line")),
            Some(Reserved::Callout) => {
                Self::callout(w, node, &get("kind"), &get("fold"), Build::attr_of(a, "id"));
            }
            // Drawn by its callout.
            Some(Reserved::CalloutTitle) => w.children(node),
            _ => return false,
        }
        true
    }
}
