//! Each run of a page's top-level nodes that are not blocks, wrapped so
//! the document styles reach it and never the blocks beside it.

use crate::render::Reserved;
use markdown::mdast::{MdxJsxFlowElement, Node};

/// The wrapping pass.
pub(super) enum Wrap {}

impl Wrap {
    pub(super) fn text(tree: &mut Node) {
        let Node::Root(root) = tree else {
            return;
        };
        let mut out = Vec::new();
        let mut run: Vec<Node> = Vec::new();
        for child in std::mem::take(&mut root.children) {
            let is_block = matches!(&child, Node::MdxJsxFlowElement(e)
                if e.name.as_deref() == Some(Reserved::Block.name()));
            if is_block {
                Self::flush(&mut run, &mut out);
                out.push(child);
            } else {
                run.push(child);
            }
        }
        Self::flush(&mut run, &mut out);
        root.children = out;
    }

    fn flush(run: &mut Vec<Node>, out: &mut Vec<Node>) {
        if run.is_empty() {
            return;
        }
        let shown = run.iter().any(|n| {
            !matches!(
                n,
                Node::Yaml(_) | Node::Toml(_) | Node::Definition(_) | Node::FootnoteDefinition(_)
            )
        });
        if !shown {
            out.append(run);
            return;
        }
        let position = match (
            run.first().and_then(Node::position),
            run.last().and_then(Node::position),
        ) {
            (Some(a), Some(b)) => Some(markdown::unist::Position {
                start: a.start.clone(),
                end: b.end.clone(),
            }),
            _ => None,
        };
        out.push(Node::MdxJsxFlowElement(MdxJsxFlowElement {
            children: std::mem::take(run),
            position,
            name: Some(Reserved::PageText.name().to_string()),
            attributes: Vec::new(),
        }));
    }
}
