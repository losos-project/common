//! The Notes pass over a parsed tree, read back as a compact string.

use losos_mdx::mdast::{AttributeContent, AttributeValue, Node};
use losos_mdx::notes::Pass;
use losos_mdx::{Attributes, Flavour};

fn parse(src: &str) -> (Node, Attributes) {
    let mut parsed = Flavour::Md.parse(&Pass::strip_comments(src)).unwrap();
    Pass::apply(&mut parsed.tree, &mut parsed.attributes);
    (parsed.tree, parsed.attributes)
}

/// The tree as a compact string: elements as `<name attrs>…</>`.
fn show(n: &Node) -> String {
    let kids = |n: &Node| {
        n.children()
            .map(|c| c.iter().map(show).collect::<String>())
            .unwrap_or_default()
    };
    match n {
        Node::Text(t) => t.value.clone(),
        Node::Break(_) => "⏎".into(),
        Node::MdxJsxTextElement(e) => {
            let a: Vec<String> = e
                .attributes
                .iter()
                .filter_map(|a| match a {
                    AttributeContent::Property(p) => Some(format!(
                        "{}={}",
                        p.name,
                        match &p.value {
                            Some(AttributeValue::Literal(v)) => v.clone(),
                            _ => String::new(),
                        }
                    )),
                    AttributeContent::Expression(_) => None,
                })
                .collect();
            format!(
                "<{} {}>{}</>",
                e.name.as_deref().unwrap_or(""),
                a.join(" "),
                kids(n)
            )
        }
        Node::MdxJsxFlowElement(e) => {
            let a: Vec<String> = e
                .attributes
                .iter()
                .filter_map(|a| match a {
                    AttributeContent::Property(p) => Some(format!(
                        "{}={}",
                        p.name,
                        match &p.value {
                            Some(AttributeValue::Literal(v)) => v.clone(),
                            _ => String::new(),
                        }
                    )),
                    AttributeContent::Expression(_) => None,
                })
                .collect();
            format!(
                "[{} {}]{}[/]",
                e.name.as_deref().unwrap_or(""),
                a.join(" "),
                kids(n)
            )
        }
        Node::Emphasis(_) => format!("*{}*", kids(n)),
        Node::Paragraph(_) => format!("¶{}¶", kids(n)),
        Node::InlineCode(c) => format!("`{}`", c.value),
        Node::Code(c) => c.value.clone(),
        _ => kids(n),
    }
}

#[test]
fn links_embeds_tags() {
    let (n, _) =
        parse("See [[Note#H|alias]] and ![[p.png|300]] #tag, #123 not, a#b not, (#in/side)");
    assert_eq!(
        show(&n),
        "¶See <losos:wikilink link=Note#H|alias>alias</> and <losos:embed link=p.png|300></> <losos:tag tag=tag>#tag</>, #123 not, a#b not, (<losos:tag tag=in/side>#in/side</>)¶"
    );
}

#[test]
fn code_is_left_alone() {
    let (n, _) = parse("`[[x]] #y` ==z==\n\n```\n[[a]] %% b %%\n```");
    assert_eq!(show(&n), "¶`[[x]] #y` <losos:mark >z</>¶[[a]] %% b %%");
}

#[test]
fn highlights_hold_other_nodes() {
    let (n, _) = parse("==hi *x*== and == not== and ==a\nb==");
    assert_eq!(
        show(&n),
        "¶<losos:mark >hi *x*</> and == not== and ==a⏎b==¶"
    );
}

#[test]
fn comments_go_lines_stay() {
    assert_eq!(
        Pass::strip_comments("a %%x%% b\n%%\ngone\n%%\nc"),
        "a       b\n  \n    \n  \nc"
    );
    assert_eq!(
        Pass::strip_comments("```\n%%kept%%\n```"),
        "```\n%%kept%%\n```"
    );
}

#[test]
fn callouts_and_alerts() {
    let (n, _) = parse("> [!tip]- Grow *fast*\n> Body [[x]]\n\n> [!NOTE]\n> GitHub\n\n> plain");
    assert_eq!(
        show(&n),
        "[losos:callout kind=tip fold=-][losos:callout-title ]Grow *fast*[/]¶Body <losos:wikilink link=x>x</>¶[/][losos:callout kind=note][losos:callout-title ][/]¶GitHub¶[/]¶plain¶"
    );
}

#[test]
fn tasks_with_obsidian_marks() {
    let (n, a) = parse("- [ ] one\n- [x] two\n- [/] half\n- plain");
    assert_eq!(
        show(&n),
        "¶<losos:task mark=  line=0></>one¶¶<losos:task mark=x line=1></>two¶¶<losos:task mark=/ line=2></>half¶¶plain¶"
    );
    let marks: Vec<String> = a
        .values()
        .flatten()
        .filter(|(k, _)| k == "data-task")
        .map(|(_, v)| v.clone())
        .collect();
    assert_eq!(marks, [" ", "x", "/"]);
}

#[test]
fn block_ids() {
    let (n, a) = parse("Para one ^p1\n\n- item ^i1\n\n| a |\n|---|\n| b |\n\n^t1");
    assert_eq!(show(&n), "¶Para one¶¶item¶ab");
    let ids: Vec<&str> = a
        .values()
        .flatten()
        .filter(|(k, _)| k == "id")
        .map(|(_, v)| v.as_str())
        .collect();
    assert_eq!(ids, ["^p1", "^i1", "^t1"]);
    let (n, _) = parse("price ^ not, x^2 ^no_good");
    assert_eq!(show(&n), "¶price ^ not, x^2 ^no_good¶");
}
