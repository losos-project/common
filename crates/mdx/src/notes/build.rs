//! The nodes the pass puts in the tree.

use crate::render::Reserved;
use markdown::mdast::{
    AttributeContent, AttributeValue, MdxJsxAttribute, MdxJsxFlowElement, MdxJsxTextElement, Node,
    Text,
};
use markdown::unist::Position;

/// Node constructors.
pub(super) enum Build {}

impl Build {
    pub(super) fn attr(name: &str, value: &str) -> AttributeContent {
        AttributeContent::Property(MdxJsxAttribute {
            name: name.to_owned(),
            value: Some(AttributeValue::Literal(value.to_owned())),
        })
    }

    /// The value of a `losos:` element's attribute.
    pub(super) fn attr_of<'a>(attrs: &'a [AttributeContent], name: &str) -> Option<&'a str> {
        attrs.iter().find_map(|a| match a {
            AttributeContent::Property(p) if p.name == name => match &p.value {
                Some(AttributeValue::Literal(v)) => Some(v.as_str()),
                _ => None,
            },
            _ => None,
        })
    }

    /// A reserved element inside a line.
    pub(super) fn inline(
        name: Reserved,
        attributes: Vec<AttributeContent>,
        children: Vec<Node>,
    ) -> Node {
        Node::MdxJsxTextElement(MdxJsxTextElement {
            children,
            position: None,
            name: Some(name.name().to_owned()),
            attributes,
        })
    }

    /// A reserved element that is a block.
    pub(super) fn flow(
        name: Reserved,
        attributes: Vec<AttributeContent>,
        children: Vec<Node>,
        position: Option<Position>,
    ) -> Node {
        Node::MdxJsxFlowElement(MdxJsxFlowElement {
            children,
            position,
            name: Some(name.name().to_owned()),
            attributes,
        })
    }

    /// Text with no place in the source.
    pub(super) fn text(value: &str) -> Node {
        Node::Text(Text {
            value: value.to_owned(),
            position: None,
        })
    }
}
