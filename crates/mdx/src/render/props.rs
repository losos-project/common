//! An element's props, checked against its entry in the element table.

use super::{Tree, Writer};
use crate::{Element, Prop};
use markdown::mdast::{AttributeContent, AttributeValue, Node};
use std::collections::BTreeMap;

/// A component's props, as [`Writer::props`] checked them.
pub(crate) type Props = BTreeMap<String, String>;

impl Writer<'_> {
    /// The element's props: None, with a problem, when a required one is
    /// missing. Each one refused is a problem and is left out.
    pub(super) fn props(&mut self, node: &Node, element: Element) -> Option<Props> {
        let name = element.name();
        let mut props = BTreeMap::new();
        for a in Tree::jsx_attributes(node).into_iter().flatten() {
            match a {
                AttributeContent::Expression(_) => {
                    self.problem(node, format!("<{name}>: spread props are not allowed"));
                }
                AttributeContent::Property(p) => {
                    if let Some(value) = self.prop(node, element, &p.name, p.value.as_ref()) {
                        props.insert(p.name.clone(), value);
                    }
                }
            }
        }
        for r in element.required() {
            if !props.contains_key(*r) {
                self.problem(node, format!("<{name}> needs {r}"));
                return None;
            }
        }
        Some(props)
    }

    /// One prop's value, or None with a problem.
    fn prop(
        &mut self,
        node: &Node,
        element: Element,
        prop: &str,
        value: Option<&AttributeValue>,
    ) -> Option<String> {
        let name = element.name();
        let Some(kind) = element.prop(prop) else {
            self.problem(node, format!("<{name}> has no prop {prop}"));
            return None;
        };
        let refused = match (value, kind) {
            (None, Prop::Flag) => return Some(String::new()),
            (None, _) => format!("<{name}>: {prop} needs a value"),
            (Some(AttributeValue::Expression(_)), _) => {
                format!("<{name}>: {prop} must be a string in quotes, not an expression")
            }
            (Some(AttributeValue::Literal(_)), Prop::Flag) => {
                format!("<{name}>: {prop} takes no value")
            }
            (Some(AttributeValue::Literal(v)), kind) if kind.accepts(v) => return Some(v.clone()),
            (Some(AttributeValue::Literal(_)), kind) => {
                format!("<{name}>: {prop} is {}", kind.wants())
            }
        };
        self.problem(node, refused);
        None
    }
}
