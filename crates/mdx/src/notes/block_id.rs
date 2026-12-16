//! `^id` at the end of a block's last line names the block, so
//! `[[note#^id]]` lands on it; on a paragraph of its own it names the
//! block before.

use super::build::Build;
use super::pass::Pass;
use crate::render::Reserved;
use markdown::mdast::{Node, Paragraph};

impl Pass<'_> {
    /// Takes the ids off `parent`'s children and names their blocks.
    pub(super) fn block_ids(&mut self, parent: &mut Node) {
        let is_item = matches!(parent, Node::ListItem(_));
        let item_at = parent.position().map(|p| p.start.offset);
        let Some(children) = parent.children_mut() else {
            return;
        };
        let mut i = 0;
        while i < children.len() {
            let alone = match &children[i] {
                Node::Paragraph(p) => Self::alone_id(p),
                _ => None,
            };
            if let (Some(id), true) = (alone, i > 0) {
                self.name_block(&mut children[i - 1], &id);
                children.remove(i);
                continue;
            }
            if let Node::Paragraph(p) = &mut children[i]
                && let Some(id) = Self::trailing_id(p)
            {
                // A list item's own paragraph may be written without its
                // <p>, so the id goes on the item.
                let (at, tag) = if is_item && i == 0 {
                    (item_at, "li")
                } else {
                    (p.position.as_ref().map(|x| x.start.offset), "p")
                };
                if let Some(at) = at {
                    self.add(at, tag, "id", format!("^{id}"));
                }
            }
            i += 1;
        }
    }

    /// Gives the block before a lone `^id` its id: by the tag it is written
    /// as, or on a callout, which draw.rs writes, as its own attribute.
    fn name_block(&mut self, block: &mut Node, id: &str) {
        let id = format!("^{id}");
        let tag = match block {
            Node::Paragraph(_) => "p",
            Node::List(l) if l.ordered => "ol",
            Node::List(_) => "ul",
            Node::Table(_) => "table",
            Node::Blockquote(_) => "blockquote",
            Node::Code(_) => "pre",
            Node::Heading(h) => match h.depth {
                1 => "h1",
                2 => "h2",
                3 => "h3",
                4 => "h4",
                5 => "h5",
                _ => "h6",
            },
            Node::MdxJsxFlowElement(e) if e.name.as_deref() == Some(Reserved::Callout.name()) => {
                e.attributes.push(Build::attr("id", &id));
                return;
            }
            _ => return,
        };
        if let Some(at) = block.position().map(|p| p.start.offset) {
            self.add(at, tag, "id", id);
        }
    }

    fn valid_id(id: &str) -> bool {
        !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
    }

    /// A paragraph that is only `^id`.
    fn alone_id(p: &Paragraph) -> Option<String> {
        let [Node::Text(t)] = p.children.as_slice() else {
            return None;
        };
        let id = t.value.trim_end().strip_prefix('^')?;
        Self::valid_id(id).then(|| id.to_owned())
    }

    /// ` ^id` at the end of the paragraph's last text, taken off it.
    fn trailing_id(p: &mut Paragraph) -> Option<String> {
        let Some(Node::Text(t)) = p.children.last_mut() else {
            return None;
        };
        let v = t.value.trim_end_matches([' ', '\t']);
        let caret = v.rfind('^')?;
        let id = &v[caret + 1..];
        if !Self::valid_id(id) {
            return None;
        }
        let before = &v[..caret];
        if !(before.ends_with(' ') || before.ends_with('\t')) {
            return None;
        }
        let id = id.to_owned();
        t.value = before.trim_end_matches([' ', '\t']).to_owned();
        if t.value.is_empty() {
            p.children.pop();
        }
        Some(id)
    }
}
