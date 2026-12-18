//! A page of an admin UI or an app, as MDX that places the page's blocks.
//!
//! Every page is a short MDX file that places blocks: the page's own
//! sections, each drawn by a component of the page (`<BoxName />`,
//! `<Apps />`). An administrator may replace that file to reorder, drop or
//! repeat blocks, set the props a block offers, and write their own text,
//! links and document components around them. What a block does inside
//! stays the page's.
//!
//! [`Registry`] is `blocks.json`: each page, and the blocks it has with
//! their props. [`PageSpec::render`] reads a page against its entry. A
//! block becomes an empty placeholder, `<losos-block data-block="Apps"
//! data-props="{...}">`, which the page swaps for the component (the
//! browser) or for the same section drawn on the server (no-JS pages).
//! Nothing in the file runs: the rules of [`crate::Flavour::Mdx`] hold, a
//! block's props are checked strings, and the placeholder can only come
//! from here, since an author writing `<losos-block>` writes an element no
//! table knows.
//!
//! Runs of the author's own text and document components at the top of
//! the page are wrapped in `div.mdx-document.mdx-page-text`, so the
//! document styles reach them and never the blocks beside them.

mod place;
mod spec;
mod wrap;

pub use spec::{BlockProp, BlockSpec, PageSpec, PropSpec, Registry};

use crate::flavour::Flavour;
use crate::outcome::Error;
use crate::parsed::{Plain, Rendered};
use crate::render::{Hook, Html, Layout, Reserved, Writer};
use crate::sanitize::Allowlist;
use markdown::mdast::Node;
use place::Placing;
use wrap::Wrap;

/// The element a block stands in for, in the HTML.
pub enum Placeholder {}

impl Placeholder {
    /// The placeholder's tag.
    #[must_use]
    pub fn tag() -> &'static str {
        "losos-block"
    }
}

impl PageSpec {
    /// Reads a page against this entry in `blocks.json` and writes it out.
    ///
    /// # Errors
    /// What [`Flavour::parse`] refuses.
    pub fn render(&self, source: &str) -> Result<Rendered, Error> {
        let mut parsed = Flavour::Mdx.parse(source)?;
        let mut problems = std::mem::take(&mut parsed.problems);
        let mut placing = Placing {
            page: self,
            problems: &mut problems,
        };
        placing.refuse_esm(&parsed.tree);
        placing.place_blocks(&mut parsed.tree);
        Wrap::text(&mut parsed.tree);
        parsed.problems = problems;
        // Its placeholders are kept by the page allowlist.
        Ok(parsed.finish(&Plain, Some(&PageHook), Allowlist::Page, Layout::Screen))
    }
}

impl Rendered {
    /// The block names a page's text places, in order, for the editor's
    /// outline and the default-file check.
    #[must_use]
    pub fn blocks_used(&self) -> Vec<String> {
        let mut out = Vec::new();
        let needle = format!("<{} data-block=\"", Placeholder::tag());
        let mut rest = self.html.as_str();
        while let Some(at) = rest.find(&needle) {
            rest = &rest[at + needle.len()..];
            if let Some(end) = rest.find('"') {
                out.push(rest[..end].to_string());
            }
        }
        out
    }
}

/// Draws the two reserved elements the passes above put in the tree.
struct PageHook;

impl Hook for PageHook {
    fn element<'a>(&self, w: &mut Writer<'a>, name: &str, node: &'a Node) -> bool {
        match Reserved::named(name) {
            Some(Reserved::Block) => {
                let block = Writer::attr(node, "block").unwrap_or_default();
                let props = Writer::attr(node, "props").unwrap_or_else(|| "{}".into());
                w.raw(&format!(
                    "<{} data-block=\"{}\" data-props=\"{}\">",
                    Placeholder::tag(),
                    Html::escape(&block),
                    Html::escape(&props)
                ));
                w.children(node);
                w.raw(&format!("</{}>", Placeholder::tag()));
                true
            }
            Some(Reserved::PageText) => {
                w.raw("<div class=\"mdx-document mdx-page-text\">");
                w.children(node);
                w.raw("</div>");
                true
            }
            _ => false,
        }
    }
}
