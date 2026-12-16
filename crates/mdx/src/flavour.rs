//! The two sets of rules a document is read by, and reading one.

use crate::guard::Guard;
use crate::limit::Limit;
use crate::outcome::{Error, Place};
use crate::parsed::{Parsed, Rendered, Resolver};
use markdown::mdast::Node;
use markdown::{Constructs, ParseOptions};
use std::collections::BTreeMap;

/// Which rules a document is read by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flavour {
    /// MDX: JSX elements from the component table; `<` and `{` are syntax.
    Mdx,
    /// Markdown as Obsidian and GitHub read it; raw HTML is allowed and
    /// sanitized like everything else.
    Md,
}

impl Flavour {
    /// The flavour a file name says, or None for a file that is neither.
    #[must_use]
    pub fn for_name(name: &str) -> Option<Flavour> {
        let ext = name.rsplit_once('.')?.1.to_ascii_lowercase();
        match ext.as_str() {
            "paper" | "slides" | "tmplt" | "note" | "mdx" => Some(Flavour::Mdx),
            "md" | "markdown" => Some(Flavour::Md),
            _ => None,
        }
    }

    /// markdown-rs's options for this flavour.
    pub(crate) fn options(self) -> ParseOptions {
        let mut constructs = Constructs {
            frontmatter: true,
            math_flow: true,
            math_text: true,
            ..Constructs::gfm()
        };
        if self == Flavour::Mdx {
            // MDX's own set, but no ESM: without a parser for it markdown-rs
            // reads `import` lines as text, which the writer then refuses.
            constructs.autolink = false;
            constructs.code_indented = false;
            constructs.html_flow = false;
            constructs.html_text = false;
            constructs.mdx_expression_flow = true;
            constructs.mdx_expression_text = true;
            constructs.mdx_jsx_flow = true;
            constructs.mdx_jsx_text = true;
        }
        ParseOptions {
            constructs,
            // `~one~` is not strikethrough in Obsidian or LosOS; `~~two~~` is.
            gfm_strikethrough_single_tilde: false,
            math_text_single_dollar: true,
            ..ParseOptions::default()
        }
    }

    /// Reads a document by this flavour's rules.
    ///
    /// # Errors
    /// Too large, too deep, or not valid MDX at all.
    pub fn parse(self, source: &str) -> Result<Parsed, Error> {
        if source.len() > Limit::Source.get() {
            return Err(Error::TooLarge {
                bytes: source.len(),
            });
        }
        if let Some(line) = Guard::source(source, self) {
            return Err(Error::TooDeep {
                place: Place { line, column: 1 },
            });
        }
        let mut tree = markdown::to_mdast(source, &self.options()).map_err(|m| Error::Syntax {
            place: match m.place.as_deref() {
                Some(markdown::message::Place::Point(p)) => Place {
                    line: p.line,
                    column: p.column,
                },
                Some(markdown::message::Place::Position(p)) => Place::of(Some(p)),
                None => Place::default(),
            },
            message: m.reason,
        })?;
        let front_matter = match &tree {
            Node::Root(root) => root.children.iter().find_map(|n| match n {
                Node::Yaml(y) => Some(y.value.clone()),
                _ => None,
            }),
            _ => None,
        };
        if let Some(place) = Guard::tree(&tree, Limit::Nesting.get()) {
            return Err(Error::TooDeep { place });
        }
        crate::autolink_notes::AutolinkNotes::split(&mut tree);
        let mut problems = Vec::new();
        crate::render::Reserved::refuse(&mut tree, &mut problems);
        Ok(Parsed {
            flavour: self,
            tree,
            front_matter,
            problems,
            attributes: BTreeMap::new(),
            lang: None,
        })
    }

    /// Reads and writes out a document in one go.
    ///
    /// # Errors
    /// What [`Flavour::parse`] refuses.
    pub fn render(self, source: &str, resolver: &dyn Resolver) -> Result<Rendered, Error> {
        Ok(self.parse(source)?.render(resolver))
    }
}
