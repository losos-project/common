//! What would make the parser or a walk recurse past its stack, found
//! before it does.

use crate::flavour::Flavour;
use crate::limit::Limit;
use crate::outcome::Place;
use markdown::mdast::Node;

/// The two checks: a cheap look at the source before parsing, and an exact
/// measure of the tree after.
pub(crate) struct Guard;

impl Guard {
    /// A line's run of quote markers, a run of emphasis markers, a line's
    /// indentation, and in MDX how deep tags open: the line (from 1) of the
    /// first past its bound. Generous, since the tree is measured exactly.
    pub(crate) fn source(source: &str, flavour: Flavour) -> Option<usize> {
        let max = Limit::Nesting.get();
        let mut open = 0usize;
        for (n, line) in source.lines().enumerate() {
            let quotes = line
                .chars()
                .take_while(|c| matches!(c, '>' | ' ' | '\t'))
                .filter(|c| *c == '>')
                .count();
            let indent = line.len() - line.trim_start().len();
            if quotes > 4 * max || indent > 8 * max {
                return Some(n + 1);
            }
            let mut run = (' ', 0usize);
            for c in line.chars() {
                run = if c == run.0 { (c, run.1 + 1) } else { (c, 1) };
                if matches!(c, '*' | '_' | '~') && run.1 > 10 * max {
                    return Some(n + 1);
                }
            }
            if flavour == Flavour::Mdx && Self::tags(line, &mut open, 4 * max) {
                return Some(n + 1);
            }
        }
        None
    }

    /// Counts the tags `line` opens and closes into `open`; true once it
    /// passes `max`.
    fn tags(line: &str, open: &mut usize, max: usize) -> bool {
        let b = line.as_bytes();
        for i in 0..b.len() {
            if b[i] != b'<' {
                continue;
            }
            match b.get(i + 1) {
                Some(b'/') => *open = open.saturating_sub(1),
                Some(c) if c.is_ascii_alphabetic() => {
                    let end = b[i..].iter().position(|c| *c == b'>').map(|e| i + e);
                    if !end.is_some_and(|e| e > 0 && b[e - 1] == b'/') {
                        *open += 1;
                    }
                }
                _ => {}
            }
            if *open > max {
                return true;
            }
        }
        false
    }

    /// The first node deeper than `max` containers, by its place. Walked
    /// with a stack of its own, not recursion.
    pub(crate) fn tree(tree: &Node, max: usize) -> Option<Place> {
        let mut stack = vec![(tree, 0usize)];
        while let Some((node, depth)) = stack.pop() {
            if depth > max {
                return Some(Place::of(node.position()));
            }
            if let Some(children) = node.children() {
                stack.extend(children.iter().map(|c| (c, depth + 1)));
            }
        }
        None
    }
}
