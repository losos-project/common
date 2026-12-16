//! `==highlight==`, which may hold other inline nodes.

use super::build::Build;
use super::inline::Inline;
use crate::render::Reserved;
use markdown::mdast::Node;

/// Text split at every `==`, the markers kept apart.
enum Item {
    Node(Node),
    Marker,
}

impl Item {
    /// Whether a highlight may open before this item: it starts with
    /// something other than a space or a break.
    fn starts_solid(item: Option<&Item>) -> bool {
        match item {
            Some(Item::Node(Node::Text(t))) => {
                t.value.chars().next().is_some_and(|c| !c.is_whitespace())
            }
            Some(Item::Node(Node::Break(_)) | Item::Marker) | None => false,
            Some(Item::Node(_)) => true,
        }
    }

    /// Whether a highlight may close after this item.
    fn ends_solid(item: Option<&Item>) -> bool {
        match item {
            Some(Item::Node(Node::Text(t))) => {
                t.value.chars().last().is_some_and(|c| !c.is_whitespace())
            }
            Some(Item::Node(Node::Break(_)) | Item::Marker) | None => false,
            Some(Item::Node(_)) => true,
        }
    }

    fn split(children: Vec<Node>) -> Vec<Item> {
        let mut items: Vec<Item> = Vec::new();
        for n in children {
            match n {
                Node::Text(t) if t.value.contains("==") => {
                    let mut rest = t.value.as_str();
                    while let Some(at) = rest.find("==") {
                        if at > 0 {
                            items.push(Item::Node(Build::text(&rest[..at])));
                        }
                        items.push(Item::Marker);
                        rest = &rest[at + 2..];
                    }
                    if !rest.is_empty() {
                        items.push(Item::Node(Build::text(rest)));
                    }
                }
                other => items.push(Item::Node(other)),
            }
        }
        items
    }

    /// The nearest closing marker on the same line after the opener at `i`.
    fn closer(items: &[Item], i: usize) -> Option<usize> {
        for j in i + 1..items.len() {
            match &items[j] {
                Item::Marker if Self::ends_solid(items.get(j - 1)) => return Some(j),
                Item::Node(Node::Break(_)) => return None,
                _ => {}
            }
        }
        None
    }
}

impl Inline {
    /// The highlights in a run of phrasing.
    pub(super) fn highlights(children: Vec<Node>) -> Vec<Node> {
        if !children
            .iter()
            .any(|n| matches!(n, Node::Text(t) if t.value.contains("==")))
        {
            return children;
        }
        let mut items = Item::split(children);
        let mut out: Vec<Node> = Vec::new();
        let mut i = 0;
        while i < items.len() {
            if let Item::Marker = items[i] {
                let close = if Item::starts_solid(items.get(i + 1)) {
                    Item::closer(&items, i)
                } else {
                    None
                };
                if let Some(j) = close {
                    let inner: Vec<Node> = items
                        .drain(i + 1..j)
                        .map(|it| match it {
                            Item::Node(n) => n,
                            Item::Marker => Build::text("=="),
                        })
                        .collect();
                    // items[i] is the opener, items[i+1] now the closer.
                    items.remove(i + 1);
                    out.push(Build::inline(
                        Reserved::Mark,
                        vec![],
                        Self::merge_text(inner),
                    ));
                } else {
                    Self::push_text(&mut out, "==");
                }
                i += 1;
                continue;
            }
            if let Item::Node(n) = std::mem::replace(&mut items[i], Item::Marker) {
                out.push(n);
            }
            i += 1;
        }
        Self::merge_text(out)
    }
}
