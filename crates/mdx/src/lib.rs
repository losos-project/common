//! MDX and Markdown to HTML, for `LosOS` Office and Notes.
//!
//! MDX is Markdown with JSX in it, and the usual MDX tools compile a
//! document to JavaScript and run it. This crate never does: it parses the
//! document with markdown-rs and writes the HTML itself. A JSX element is
//! one of `LosOS`'s components or a few plain HTML elements ([`Element`]),
//! its props are strings checked against that table, and expressions,
//! `import` and `export` are refused. Whatever comes out then passes an
//! allowlist of tags, attributes and URL schemes (`sanitize/`), so neither
//! a document nor a bug in the writer can put a script, an event handler
//! or a `style` attribute on a page.
//!
//! A refusal is a [`Problem`], not a failure: the page still draws the
//! document, with the refused part as plain text, and says what was
//! refused. An export asks for [`Rendered::strict`] instead.
//!
//! The two flavours share everything but the parser's rules: [`Flavour::Mdx`]
//! for `.paper`, `.slides`, `.tmplt`, `.note` and `.mdx`, [`Flavour::Md`]
//! for `.md`, where `<` and `{` are plain text and raw HTML is allowed
//! through the same allowlist.

mod autolink_notes;
mod date;
mod element;
mod element_props;
mod figures;
mod flavour;
mod guard;
mod limit;
mod math;
pub mod notes;
mod outcome;
pub mod page;
mod parsed;
mod prop;
mod render;
mod sanitize;
#[cfg(feature = "wasm")]
mod wasm;

pub use date::Lang;
pub use element::Element;
pub use flavour::Flavour;
pub use limit::Limit;
pub use markdown::mdast;
pub use math::Equation;
pub use outcome::{Error, Heading, Link, Place, Problem};
pub use parsed::{Attributes, Parsed, Plain, Rendered, Resolver};
pub use prop::Prop;
pub use render::{Hook, Reserved, Writer};

/// A `<Chart>`'s data as it reads, and the value axis it is drawn on.
pub mod chart {
    pub use crate::figures::{Axis, Data, Refusal};
}
