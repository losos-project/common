//! The passes over a page's tree: each block becomes a reserved element
//! with its props checked, and the author's own text is wrapped.

use super::spec::{BlockProp, BlockSpec, PageSpec};
use crate::element::Element;
use crate::outcome::Problem;
use crate::render::{Reserved, Tree};
use markdown::mdast::{AttributeContent, AttributeValue, MdxJsxAttribute, MdxJsxFlowElement, Node};

/// One page's passes, and the problems they find.
pub(super) struct Placing<'a> {
    pub(super) page: &'a PageSpec,
    pub(super) problems: &'a mut Vec<Problem>,
}

impl Placing<'_> {
    /// `import` and `export` lines at the top of the page, before they are
    /// wrapped where the writer's own check would not see them.
    pub(super) fn refuse_esm(&mut self, tree: &Node) {
        for c in tree.children().into_iter().flatten() {
            if let Node::Paragraph(_) = c {
                let text = Tree::plain_text(c);
                if text.starts_with("import ") || text.starts_with("export ") {
                    self.problem(c, "import and export are not allowed".into());
                }
            }
        }
    }

    fn problem(&mut self, node: &Node, message: String) {
        self.problems.push(Problem::at(node, message));
    }

    /// Turns each of the page's blocks into the reserved element the hook
    /// draws; anything else with a name the page and the element table do
    /// not know becomes its children and a problem.
    pub(super) fn place_blocks(&mut self, node: &mut Node) {
        let flow = matches!(node, Node::MdxJsxFlowElement(_));
        let name = Tree::jsx_name(node).map(str::to_string);
        if let Some(name) = name.filter(|n| !Reserved::holds(n)) {
            if let Some(spec) = self.page.blocks.get(&name) {
                if flow {
                    self.block(node, &name, spec);
                } else {
                    self.problem(node, format!("<{name} /> goes on a line of its own"));
                    Self::unname(node);
                }
            } else if Element::find(&name).is_none() {
                self.problem(
                    node,
                    format!("<{name}> is not a block of this page or a LosOS component"),
                );
                Self::unname(node);
            }
        }
        if let Some(children) = node.children_mut() {
            for child in children {
                self.place_blocks(child);
            }
        }
    }

    /// An element drawn as its children alone.
    fn unname(node: &mut Node) {
        match node {
            Node::MdxJsxFlowElement(e) => e.name = None,
            Node::MdxJsxTextElement(e) => e.name = None,
            _ => {}
        }
    }

    fn block(&mut self, node: &mut Node, name: &str, spec: &BlockSpec) {
        let Node::MdxJsxFlowElement(e) = node else {
            return;
        };
        let at = Node::MdxJsxFlowElement(MdxJsxFlowElement {
            children: Vec::new(),
            position: e.position.clone(),
            name: None,
            attributes: Vec::new(),
        });
        let mut props = serde_json::Map::new();
        for a in &e.attributes {
            match a {
                AttributeContent::Expression(_) => {
                    self.problem(&at, format!("<{name}>: spread props are not allowed"));
                }
                AttributeContent::Property(p) => {
                    if let Some(value) = self.prop(&at, name, spec, p) {
                        props.insert(p.name.clone(), value);
                    }
                }
            }
        }
        let mut fine = true;
        for (prop, p) in &spec.props {
            if p.required && !props.contains_key(prop) {
                self.problem(&at, format!("<{name}> needs {prop}"));
                fine = false;
            }
        }
        if !spec.children && !e.children.is_empty() {
            self.problem(&at, format!("<{name} /> takes nothing inside it"));
            e.children.clear();
        }
        if !fine {
            e.name = None;
            e.attributes.clear();
            return;
        }
        e.name = Some(Reserved::Block.name().to_string());
        e.attributes = vec![
            Self::literal("block", name),
            Self::literal("props", &serde_json::Value::Object(props).to_string()),
        ];
    }

    /// One prop's value as JSON, or None with a problem.
    fn prop(
        &mut self,
        at: &Node,
        name: &str,
        spec: &BlockSpec,
        p: &MdxJsxAttribute,
    ) -> Option<serde_json::Value> {
        let Some(prop) = spec.props.get(&p.name) else {
            self.problem(at, format!("<{name}> has no prop {}", p.name));
            return None;
        };
        let refused = match (&p.value, &prop.kind) {
            (None, BlockProp::Flag) => return Some(serde_json::Value::Bool(true)),
            (None, _) => format!("<{name}>: {} needs a value", p.name),
            (Some(AttributeValue::Expression(_)), _) => format!(
                "<{name}>: {} must be a string in quotes, not an expression",
                p.name
            ),
            (Some(AttributeValue::Literal(v)), kind) => match kind.accepts(v) {
                Ok(()) => return Some(serde_json::Value::String(v.clone())),
                Err(wants) => format!("<{name}>: {} is {wants}", p.name),
            },
        };
        self.problem(at, refused);
        None
    }

    fn literal(name: &str, value: &str) -> AttributeContent {
        AttributeContent::Property(MdxJsxAttribute {
            name: name.to_string(),
            value: Some(AttributeValue::Literal(value.to_string())),
        })
    }
}
