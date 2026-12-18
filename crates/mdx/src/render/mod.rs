//! mdast to HTML. Every tag and attribute the output can hold is written
//! here, by name; the document supplies only text, which is escaped, and
//! the strings the element table lets through. `sanitize/` then checks
//! the result once more.

mod footnotes;
mod jsx;
mod jsx_blocks;
mod leaf;
mod lists;
mod node;
mod props;
mod reserved;
mod text;
mod tracker;
mod tracker_keys;
mod writer;

pub(crate) use footnotes::Layout;
pub use reserved::Reserved;
pub(crate) use text::{Html, Tree};

use crate::date::Lang;
use crate::flavour::Flavour;
use crate::outcome::{Heading, Link, Problem};
use crate::parsed::{Attributes, Parsed, Resolver};
use markdown::mdast::Node;
use std::collections::HashMap;

/// Draws the reserved `losos:` elements a pass put in the tree.
pub trait Hook {
    /// Writes `node`, a reserved element named `name`, and says whether it
    /// did. One it does not know is drawn as its children.
    fn element<'a>(&self, w: &mut Writer<'a>, name: &str, node: &'a Node) -> bool;
}

/// The HTML being written, handed to a [`Hook`].
pub struct Writer<'a> {
    out: String,
    flavour: Flavour,
    resolver: &'a dyn Resolver,
    hook: Option<&'a dyn Hook>,
    attributes: &'a Attributes,
    definitions: HashMap<String, (String, Option<String>)>,
    /// The footnotes, and where they are written.
    notes: footnotes::Notes<'a>,
    slugs: HashMap<String, usize>,
    headings: Vec<Heading>,
    links: Vec<Link>,
    problems: Vec<Problem>,
    depth: usize,
    /// In a tight list, a paragraph is written without its `<p>`.
    tight: bool,
    /// Inside `<Row header>`, cells are `<th>`.
    header_row: bool,
    /// What a `<Date>` or a caption's label is written in.
    pub(crate) lang: Lang,
    /// The numbered figures, tables and listings, counted before writing.
    pub(crate) figures: crate::figures::Numbering,
}

/// What writing a document gave.
pub(crate) struct Output {
    pub(crate) html: String,
    pub(crate) headings: Vec<Heading>,
    pub(crate) links: Vec<Link>,
    pub(crate) problems: Vec<Problem>,
}

impl Output {
    /// Where `<TableOfContents>` puts the headings, once they are all known.
    pub(crate) fn toc_mark() -> &'static str {
        "<!--losos-toc-->"
    }

    /// Writes a parsed document out, before the allowlist.
    pub(crate) fn write(
        parsed: &Parsed,
        resolver: &dyn Resolver,
        hook: Option<&dyn Hook>,
        (lang, layout): (Lang, Layout),
    ) -> Output {
        let figures = crate::figures::Numbering::count(&parsed.tree);
        let mut w = Writer {
            out: String::new(),
            flavour: parsed.flavour,
            resolver,
            hook,
            attributes: &parsed.attributes,
            definitions: HashMap::new(),
            notes: footnotes::Notes::new(layout),
            slugs: figures.ids().map(|id| (id.to_string(), 1)).collect(),
            headings: Vec::new(),
            links: Vec::new(),
            problems: Vec::new(),
            depth: 0,
            tight: false,
            header_row: false,
            lang,
            figures,
        };
        w.collect(&parsed.tree);
        w.node(&parsed.tree);
        w.footnote_section();
        if w.out.contains(Self::toc_mark()) {
            let toc = Self::toc(&w.headings);
            w.out = w.out.replace(Self::toc_mark(), &toc);
        }
        Output {
            html: w.out,
            headings: w.headings,
            links: w.links,
            problems: w.problems,
        }
    }

    /// The headings as nested lists of links.
    fn toc(headings: &[Heading]) -> String {
        let mut s = String::new();
        let mut open: Vec<u8> = Vec::new();
        for h in headings {
            while open.last().is_some_and(|l| *l > h.level) {
                s.push_str("</li></ol>");
                open.pop();
            }
            if open.last() == Some(&h.level) {
                s.push_str("</li>");
            } else {
                s.push_str("<ol>");
                open.push(h.level);
            }
            s.push_str("<li><a href=\"#");
            s.push_str(&Html::escape(&h.id));
            s.push_str("\">");
            s.push_str(&Html::escape(&h.text));
            s.push_str("</a>");
        }
        for _ in open {
            s.push_str("</li></ol>");
        }
        s
    }
}
