//! The `losos:` namespace: elements only a pass over the tree may put in
//! it, which an author cannot write.

use crate::outcome::{Place, Problem};
use markdown::mdast::Node;

/// The reserved elements, each drawn by a [`super::Hook`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reserved {
    /// Notes: `[[note]]`.
    Wikilink,
    /// Notes: `![[file]]`.
    Embed,
    /// Notes: `#tag`.
    Tag,
    /// Notes: `==highlight==`.
    Mark,
    /// Notes: `> [!kind]` and its title.
    Callout,
    CalloutTitle,
    /// Notes: a task's box.
    Task,
    /// Pages: a block's placeholder, and the author's own text.
    Block,
    PageText,
}

impl Reserved {
    /// The namespace every reserved name starts with.
    #[must_use]
    pub fn namespace() -> &'static str {
        "losos:"
    }

    /// The element's name in the tree.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Reserved::Wikilink => "losos:wikilink",
            Reserved::Embed => "losos:embed",
            Reserved::Tag => "losos:tag",
            Reserved::Mark => "losos:mark",
            Reserved::Callout => "losos:callout",
            Reserved::CalloutTitle => "losos:callout-title",
            Reserved::Task => "losos:task",
            Reserved::Block => "losos:block",
            Reserved::PageText => "losos:page-text",
        }
    }

    /// The reserved element a name is, if it is one.
    #[must_use]
    pub fn named(name: &str) -> Option<Reserved> {
        [
            Reserved::Wikilink,
            Reserved::Embed,
            Reserved::Tag,
            Reserved::Mark,
            Reserved::Callout,
            Reserved::CalloutTitle,
            Reserved::Task,
            Reserved::Block,
            Reserved::PageText,
        ]
        .into_iter()
        .find(|r| r.name() == name)
    }

    /// Whether a name is in the namespace.
    #[must_use]
    pub fn holds(name: &str) -> bool {
        name.starts_with(Self::namespace())
    }

    /// Refuses the namespace in what an author wrote: such an element
    /// becomes a fragment (its children stay) and a problem.
    pub(crate) fn refuse(node: &mut Node, problems: &mut Vec<Problem>) {
        let (name, position) = match node {
            Node::MdxJsxFlowElement(e) => (&mut e.name, e.position.as_ref()),
            Node::MdxJsxTextElement(e) => (&mut e.name, e.position.as_ref()),
            _ => (&mut None, None),
        };
        if name.as_deref().is_some_and(Self::holds) {
            problems.push(Problem {
                place: Place::of(position),
                message: format!(
                    "<{}> is reserved for LosOS",
                    name.as_deref().unwrap_or_default()
                ),
            });
            *name = None;
        }
        if let Some(children) = node.children_mut() {
            for child in children {
                Self::refuse(child, problems);
            }
        }
    }
}
