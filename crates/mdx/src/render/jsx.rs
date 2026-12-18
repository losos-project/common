//! A JSX element: a reserved one goes to the hook, a known one to its
//! writer with its props checked, anything else is refused.

use super::props::Props;
use super::{Html, Output, Reserved, Tree, Writer};
use crate::element::Element;
use markdown::mdast::Node;

impl<'a> Writer<'a> {
    pub(super) fn jsx(&mut self, node: &'a Node) {
        let Some(name) = Tree::jsx_name(node) else {
            return self.children(node);
        };
        if Reserved::holds(name) {
            if let Some(hook) = self.hook
                && hook.element(self, name, node)
            {
                return;
            }
            return self.children(node);
        }
        let Some(element) = Element::find(name) else {
            self.problem(node, format!("<{name}> is not a LosOS component"));
            return self.children(node);
        };
        let Some(props) = self.props(node, element) else {
            return self.children(node);
        };
        let flow = matches!(node, Node::MdxJsxFlowElement(_));
        self.element(node, element, &props, flow);
    }

    fn element(&mut self, node: &'a Node, element: Element, props: &Props, flow: bool) {
        let get = |k: &str| props.get(k).cloned().unwrap_or_default();
        match element {
            Element::Callout => self.callout(node, props),
            Element::Details => self.details(node, props),
            Element::Columns => self.section("div", "mdx-columns", node),
            Element::Column => self.section("div", "mdx-column", node),
            Element::Tabs => self.section("div", "mdx-tabs", node),
            Element::Notes => self.section("aside", "mdx-speaker-notes", node),
            Element::Header => self.section("header", "mdx-page-header", node),
            Element::Footer => self.section("footer", "mdx-page-footer", node),
            Element::Tab => self.tab(node, &get("label")),
            Element::Figure => self.figure(node, props),
            Element::Embed => self.embed(node, props, flow),
            Element::Button => self.button(node, props, flow),
            Element::Slide => {
                let mut attrs = vec![("class", "mdx-slide".to_string())];
                if let Some(layout) = props.get("layout") {
                    attrs.push(("data-layout", layout.clone()));
                }
                self.open("section", node, &attrs);
                self.blocks(node);
                self.close("section");
            }
            Element::PageBreak => self.raw("<div class=\"page-break\"></div>"),
            Element::TableOfContents => {
                self.open("nav", node, &[("class", "mdx-toc".into())]);
                if let Some(t) = props.get("title") {
                    self.raw("<p class=\"mdx-toc-title\">");
                    self.text(t);
                    self.raw("</p>");
                }
                // Filled in once every heading is known.
                self.raw(Output::toc_mark());
                self.close("nav");
            }
            Element::PageNumber => self.raw("<span class=\"mdx-page-number\"></span>"),
            Element::LetterPart => self.letter_part(node, &get("part")),
            Element::Table => self.component_table(node, props),
            Element::Ref => self.reference(node, props),
            Element::ListOfFigures => self.figure_list(node, props),
            Element::Row => {
                let was = self.header_row;
                self.header_row = props.contains_key("header");
                self.open("tr", node, &[]);
                self.children(node);
                self.close("tr");
                self.header_row = was;
            }
            Element::Cell => self.cell(node, props),
            Element::Comment => self.comment(node, props, flow),
            Element::Equation => {
                let inline = props.contains_key("inline") || !flow;
                self.math(&get("tex"), !inline);
            }
            Element::Chart => self.chart(node, props),
            Element::Mention => {
                let login = get("login");
                self.raw(&format!(
                    "<span class=\"mdx-mention\" data-login=\"{}\">@",
                    Html::escape(&login)
                ));
                self.text(&login);
                self.raw("</span>");
            }
            Element::Date => self.date(node, props),
            Element::Issue => self.issue(node, props, flow),
            Element::Board => self.board(node, props),
            Element::Br => self.raw("<br>"),
            Element::Abbr => {
                match props.get("title") {
                    Some(t) => self.raw(&format!("<abbr title=\"{}\">", Html::escape(t))),
                    None => self.raw("<abbr>"),
                }
                self.children(node);
                self.close("abbr");
            }
            // The other plain elements are themselves, with no attributes.
            Element::Kbd
            | Element::Mark
            | Element::Strike
            | Element::Small
            | Element::Sub
            | Element::Sup
            | Element::Underline => {
                if flow {
                    self.raw("<p>");
                }
                self.wrap(element.name(), node);
                if flow {
                    self.raw("</p>");
                }
            }
        }
    }

    /// A component that is one element of a class around its blocks.
    fn section(&mut self, tag: &str, class: &str, node: &'a Node) {
        self.open(tag, node, &[("class", class.to_string())]);
        self.blocks(node);
        self.close(tag);
    }
}
