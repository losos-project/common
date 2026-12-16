//! Notes: a note the way Obsidian and GitHub read it, in either flavour.
//! `.note` files are MDX and `.md` files Markdown, and both carry
//! Obsidian's own syntax on top: [[wikilinks]] and ![[embeds]], #tags,
//! ==highlights==, %%comments%%, callouts, Obsidian's task marks, ^block
//! ids and single line breaks kept as breaks. [`Pass`] finds it in the
//! parsed tree and `draw.rs` writes it, through the same allowlist as
//! everything else.
//!
//! [`Note::from_markdown`] turns a `.md` note into a `.note` that says the
//! same thing.

mod block_id;
mod build;
mod callout;
mod comments;
mod convert;
mod convert_walk;
mod draw;
mod draw_link;
mod highlight;
mod inline;
mod link;
mod pass;
mod task;

pub use convert::{Convert, Refused};
pub use link::LinkParts;
pub use pass::Pass;

use crate::flavour::Flavour;
use crate::limit::Limit;
use crate::outcome::{Error, Place};
use crate::parsed::{Plain, Rendered, Resolver};

/// A note, read with Obsidian's syntax.
pub struct Note;

impl Note {
    /// A note, written out as sanitized HTML. Heading and task lines count
    /// from the top of the file, front matter included.
    ///
    /// # Errors
    /// What [`Flavour::parse`] refuses.
    pub fn render(
        source: &str,
        flavour: Flavour,
        resolver: &dyn Resolver,
    ) -> Result<Rendered, Error> {
        let text = Pass::strip_comments(source);
        let mut parsed = flavour.parse(&text)?;
        Pass::apply(&mut parsed.tree, &mut parsed.attributes);
        Ok(parsed.render_with(resolver, Some(&draw::Draw)))
    }

    /// A `.md` note as MDX for a `.note` ([`Convert`]), refused when it
    /// would not keep the note's headings and links.
    ///
    /// # Errors
    /// [`Error::Syntax`] with the line, or what reading the note refuses.
    pub fn from_markdown(source: &str) -> Result<String, Error> {
        if source.len() > Limit::Source.get() {
            return Err(Error::TooLarge {
                bytes: source.len(),
            });
        }
        let refused = |line: usize, message: String| Error::Syntax {
            place: Place { line, column: 1 },
            message,
        };
        let note = Convert::md_to_mdx(source).map_err(|r| refused(r.line, r.reason))?;
        // The same outline and the same links, or it is not the same note.
        let before = Self::render(source, Flavour::Md, &Plain)?;
        let after = Self::render(&note, Flavour::Mdx, &Plain)?;
        let moved = before
            .headings
            .iter()
            .enumerate()
            .find(|(i, h)| after.headings.get(*i) != Some(h));
        if let Some((_, h)) = moved {
            return Err(refused(
                h.line + 1,
                format!("the heading \"{}\" would change", h.text),
            ));
        }
        if before.headings.len() != after.headings.len() || before.links != after.links {
            let differs = before.links.iter().zip(&after.links).find(|(a, b)| a != b);
            let what = differs.map_or_else(|| "a link".to_owned(), |(a, _)| a.target.clone());
            let line = source
                .lines()
                .position(|l| l.contains(&what))
                .map_or(1, |n| n + 1);
            return Err(refused(
                line,
                format!("{what} would read differently as MDX"),
            ));
        }
        Ok(note)
    }
}
