//! `- [ ]`, `- [x]` and Obsidian's other task marks.

use super::build::Build;
use super::pass::Pass;
use crate::render::Reserved;
use markdown::mdast::{ListItem, Node, Paragraph};

impl Pass<'_> {
    /// A box at the start of a task item, and the item marked for the
    /// stylesheet. Says whether the item is a task. Items are seen once,
    /// from their list.
    pub(super) fn task(&mut self, item: &mut ListItem) -> bool {
        let line = item
            .position
            .as_ref()
            .map(|p| p.start.line.saturating_sub(1));
        let mark = match item.checked {
            Some(true) => Some('x'),
            Some(false) => Some(' '),
            None => Self::strip_mark(item),
        };
        let Some(mark) = mark else { return false };
        // Drawn here, with its line, rather than as the writer's glyph.
        item.checked = None;
        if let Some(at) = item.position.as_ref().map(|p| p.start.offset) {
            self.add(at, "li", "class", "task-list-item".into());
            self.add(at, "li", "data-task", mark.to_string());
        }
        let mut attrs = vec![Build::attr("mark", &mark.to_string())];
        if let Some(line) = line {
            attrs.push(Build::attr("line", &line.to_string()));
        }
        let boxed = Build::inline(Reserved::Task, attrs, vec![]);
        match item.children.first_mut() {
            Some(Node::Paragraph(p)) => p.children.insert(0, boxed),
            _ => item.children.insert(
                0,
                Node::Paragraph(Paragraph {
                    children: vec![boxed],
                    position: None,
                }),
            ),
        }
        true
    }

    /// An Obsidian mark GFM does not know (`[/]`, `[-]`, …), taken off the
    /// text.
    fn strip_mark(item: &mut ListItem) -> Option<char> {
        let Some(Node::Paragraph(p)) = item.children.first_mut() else {
            return None;
        };
        let Some(Node::Text(t)) = p.children.first_mut() else {
            return None;
        };
        let b = t.value.as_bytes();
        if b.len() < 4 || b[0] != b'[' || b[2] != b']' || !(b[3] == b' ' || b[3] == b'\t') {
            return None;
        }
        let mark = char::from(b[1]);
        if !" xX/-><!?*\"lbiSIpcfkwud".contains(mark) {
            return None;
        }
        t.value = t.value[4..].to_owned();
        if t.value.is_empty() {
            p.children.remove(0);
        }
        Some(mark)
    }
}
