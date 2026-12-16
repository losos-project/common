//! Each kind of mdast node as HTML.

use super::{Reserved, Tree, Writer};
use crate::element::Element;
use crate::flavour::Flavour;
use crate::limit::Limit;
use markdown::mdast::Node;

impl<'a> Writer<'a> {
    /// Writes a node, or past [`Limit::Depth`] its text.
    pub(crate) fn node(&mut self, node: &'a Node) {
        let max = Limit::Depth.get();
        if self.depth >= max {
            if self.depth == max {
                self.problem(node, "nested too deep; the rest is shown as text");
            }
            self.text(&Tree::plain_text(node));
            return;
        }
        self.depth += 1;
        self.node_inner(node);
        self.depth -= 1;
    }

    fn node_inner(&mut self, node: &'a Node) {
        match node {
            Node::Root(_) => {
                self.refuse_esm(node);
                self.blocks(node);
            }
            Node::Paragraph(_) => self.paragraph(node),
            Node::Heading(h) => self.heading(node, h.depth),
            Node::Text(t) => self.text(&t.value),
            Node::Emphasis(_) => self.wrap("em", node),
            Node::Strong(_) => self.wrap("strong", node),
            Node::Delete(_) => self.wrap("del", node),
            Node::Break(_) => self.raw("<br>"),
            Node::ThematicBreak(_) => self.raw("<hr>"),
            Node::InlineCode(c) => {
                self.raw("<code>");
                self.text(&c.value);
                self.raw("</code>");
            }
            Node::Code(c) => self.code(node, c.lang.as_deref(), &c.value),
            Node::InlineMath(m) => self.math(&m.value, false),
            Node::Math(m) => self.math(&m.value, true),
            Node::Blockquote(_) => {
                self.open("blockquote", node, &[]);
                self.blocks(node);
                self.close("blockquote");
            }
            Node::List(l) => self.list(node, l),
            Node::ListItem(i) => self.list_item(node, i),
            Node::Link(l) => self.anchor(node, &l.url, l.title.clone()),
            Node::LinkReference(r) => {
                match self.definitions.get(&r.identifier.to_lowercase()).cloned() {
                    Some((url, title)) => self.anchor(node, &url, title),
                    None => self.children(node),
                }
            }
            Node::Image(i) => {
                let src = self.href(node, &i.url, true);
                self.image(&src, &i.alt, i.title.as_deref());
            }
            Node::ImageReference(r) => {
                match self.definitions.get(&r.identifier.to_lowercase()).cloned() {
                    Some((url, title)) => {
                        let src = self.href(node, &url, true);
                        self.image(&src, &r.alt, title.as_deref());
                    }
                    None => self.text(&r.alt),
                }
            }
            Node::Definition(_) | Node::FootnoteDefinition(_) | Node::Yaml(_) | Node::Toml(_) => {}
            Node::FootnoteReference(f) => self.footnote_reference(f),
            Node::Table(t) => self.table(node, t),
            Node::TableRow(_) | Node::TableCell(_) => self.children(node),
            Node::Html(h) => self.raw(&h.value),
            Node::MdxFlowExpression(e) => {
                self.problem(node, Self::expression_refused());
                self.raw("<p>");
                self.text(&format!("{{{}}}", e.value));
                self.raw("</p>");
            }
            Node::MdxTextExpression(e) => {
                self.problem(node, Self::expression_refused());
                self.text(&format!("{{{}}}", e.value));
            }
            Node::MdxjsEsm(_) => self.problem(node, "import and export are not allowed"),
            Node::MdxJsxFlowElement(_) | Node::MdxJsxTextElement(_) => self.jsx(node),
        }
    }

    fn expression_refused() -> &'static str {
        "expressions in braces are not run; write \\{ for a brace"
    }

    /// Without an ESM parser, markdown-rs reads `import x from "y"` as a
    /// paragraph. In MDX that line would run code, so it is refused here.
    fn refuse_esm(&mut self, root: &'a Node) {
        if self.flavour != Flavour::Mdx {
            return;
        }
        for c in root.children().into_iter().flatten() {
            if let Node::Paragraph(_) = c {
                let text = Tree::plain_text(c);
                if text.starts_with("import ") || text.starts_with("export ") {
                    self.problem(c, "import and export are not allowed");
                }
            }
        }
    }

    /// A paragraph that holds nothing but block elements (`<Row>` lines in
    /// a `<Table>`, a lone `<PageBreak />`): written without its `<p>`.
    pub(super) fn only_blocks(node: &Node) -> bool {
        let children = node.children().map(Vec::as_slice).unwrap_or_default();
        let mut any = false;
        for c in children {
            match c {
                Node::Text(t) if t.value.trim().is_empty() => {}
                Node::MdxJsxTextElement(e) => match e.name.as_deref() {
                    Some(n) if Reserved::holds(n) => return false,
                    Some(n) if Element::find(n).is_some_and(Element::is_inline) => return false,
                    _ => any = true,
                },
                _ => return false,
            }
        }
        any
    }
}
