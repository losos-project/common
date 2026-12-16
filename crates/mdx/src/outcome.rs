//! What reading a document finds: places, problems, errors, headings and
//! links.

use crate::limit::Limit;
use serde::Serialize;

/// A place in the source, from 1, like an editor's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Place {
    pub line: usize,
    pub column: usize,
}

impl Place {
    /// Where a node starts, or line 0 for one with no position.
    pub(crate) fn of(position: Option<&markdown::unist::Position>) -> Place {
        position
            .map(|p| Place {
                line: p.start.line,
                column: p.start.column,
            })
            .unwrap_or_default()
    }
}

/// Something the document asked for and did not get.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Problem {
    pub place: Place,
    pub message: String,
}

impl Problem {
    /// A problem at a node.
    pub(crate) fn at(node: &markdown::mdast::Node, message: String) -> Problem {
        Problem {
            place: Place::of(node.position()),
            message,
        }
    }
}

/// A document that could not be read at all.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub enum Error {
    /// Not valid MDX (an unclosed `<`, an unbalanced `{`). The editor shows
    /// it where it is.
    Syntax { place: Place, message: String },
    /// Over [`Limit::Source`].
    TooLarge { bytes: usize },
    /// Nested deeper than [`Limit::Nesting`]: quotes in quotes, elements in
    /// elements. The parser recurses, and a stack is finite.
    TooDeep { place: Place },
    /// An export was asked for, and the document has these problems.
    Refused(Vec<Problem>),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Syntax { place, message } => {
                write!(f, "line {}, column {}: {message}", place.line, place.column)
            }
            Error::TooLarge { bytes } => {
                write!(
                    f,
                    "the document is {bytes} bytes, over {}",
                    Limit::Source.get()
                )
            }
            Error::TooDeep { place } => write!(
                f,
                "line {}: nested more than {} levels deep",
                place.line,
                Limit::Nesting.get()
            ),
            Error::Refused(problems) => {
                let first = problems.first().map_or("", |p| p.message.as_str());
                write!(f, "{} problem(s), first: {first}", problems.len())
            }
        }
    }
}

impl std::error::Error for Error {}

/// A heading, for the outline and for links to it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Heading {
    pub level: u8,
    pub text: String,
    /// The `id` it carries in the HTML.
    pub id: String,
    /// Its line in the source, from 0, front matter counted.
    pub line: usize,
}

/// A link or picture the document points at.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Link {
    /// As written.
    pub target: String,
    /// A picture (or, in Notes, an embed) rather than a link.
    pub embed: bool,
    /// http, https or mailto, rather than something on the machine.
    pub external: bool,
}
