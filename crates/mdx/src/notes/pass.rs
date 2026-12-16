//! Obsidian's Markdown on top of `CommonMark`, GFM and MDX: [[wikilinks]]
//! and ![[embeds]], #tags, ==highlights==, %%comments%%, callouts (and
//! GitHub's alerts, the same syntax), Obsidian's task marks, ^block ids
//! and single line breaks kept as breaks.
//!
//! markdown-rs has no syntax extensions, so this is a pass over the tree
//! it parsed. What the pass finds becomes elements in the reserved
//! `losos:` namespace, which an author cannot write (parsing refuses
//! them), and `draw.rs` draws them. Attributes for elements the writer
//! opens itself (a block's id, a task item's mark) go in the parse's
//! attribute table, keyed by the node's start offset and its tag.

use super::comments::Comments;
use super::inline::Inline;
use crate::parsed::Attributes;
use crate::render::Reserved;
use markdown::mdast::Node;

/// The pass over a parsed note, and the attributes it adds.
pub struct Pass<'a> {
    attributes: &'a mut Attributes,
}

impl<'a> Pass<'a> {
    /// A note's text with its %%comments%% blanked out, lines and columns
    /// kept, before it is parsed.
    #[must_use]
    pub fn strip_comments(text: &str) -> String {
        Comments::strip(text)
    }

    /// Runs the pass over a parsed note's tree, adding to `attributes`.
    pub fn apply(root: &mut Node, attributes: &'a mut Attributes) {
        Pass { attributes }.block(root);
    }

    /// Adds an attribute to the element written for the node at `at`.
    pub(super) fn add(&mut self, at: usize, tag: &str, name: &str, value: String) {
        self.attributes
            .entry((at, tag.to_owned()))
            .or_default()
            .push((name.to_owned(), value));
    }

    /// Flow: callouts, task items and block ids, then the text inside.
    fn block(&mut self, node: &mut Node) {
        match node {
            Node::Code(_)
            | Node::Math(_)
            | Node::Html(_)
            | Node::Yaml(_)
            | Node::Toml(_)
            | Node::Link(_)
            | Node::LinkReference(_)
            | Node::InlineCode(_)
            | Node::InlineMath(_) => return,
            // What the pass made: their text is already read.
            Node::MdxJsxTextElement(e)
                if e.name
                    .as_deref()
                    .and_then(Reserved::named)
                    .is_some_and(|r| {
                        matches!(
                            r,
                            Reserved::Wikilink | Reserved::Embed | Reserved::Tag | Reserved::Task
                        )
                    }) =>
            {
                return;
            }
            _ => {}
        }
        if let Node::Blockquote(_) = node
            && let Some(callout) = Self::callout(node)
        {
            *node = callout;
        }
        if let Node::List(list) = node {
            let tasks = list
                .children
                .iter_mut()
                .fold(false, |any, item| match item {
                    Node::ListItem(i) => self.task(i) || any,
                    _ => any,
                });
            if let (true, Some(at)) = (tasks, list.position.as_ref().map(|p| p.start.offset)) {
                let tag = if list.ordered { "ol" } else { "ul" };
                self.add(at, tag, "class", "contains-task-list".into());
            }
        }
        let Some(children) = node.children_mut() else {
            return;
        };
        // Phrasing holders get the inline pass.
        if children.iter().any(Self::is_phrasing) {
            let taken = std::mem::take(children);
            *children = Inline::run(taken);
        }
        for child in children.iter_mut() {
            self.block(child);
        }
        self.block_ids(node);
    }

    fn is_phrasing(n: &Node) -> bool {
        matches!(
            n,
            Node::Text(_)
                | Node::Emphasis(_)
                | Node::Strong(_)
                | Node::Delete(_)
                | Node::InlineCode(_)
                | Node::InlineMath(_)
                | Node::Break(_)
                | Node::Link(_)
                | Node::LinkReference(_)
                | Node::Image(_)
                | Node::ImageReference(_)
                | Node::FootnoteReference(_)
                | Node::MdxJsxTextElement(_)
                | Node::MdxTextExpression(_)
                | Node::Html(_)
        )
    }
}
