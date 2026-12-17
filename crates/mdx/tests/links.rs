//! What a document becomes: links, a pass's attributes, reserved names,
//! the tree and dates.

use losos_mdx::{Flavour, Plain, Rendered, Resolver};

/// The old free function, so the cases read as they did.
fn render(
    source: &str,
    flavour: Flavour,
    resolver: &dyn losos_mdx::Resolver,
) -> Result<losos_mdx::Rendered, losos_mdx::Error> {
    flavour.render(source, resolver)
}

fn parse(source: &str, flavour: Flavour) -> Result<losos_mdx::Parsed, losos_mdx::Error> {
    flavour.parse(source)
}

fn mdx(source: &str) -> Rendered {
    render(source, Flavour::Mdx, &Plain).unwrap()
}

struct Vault;
impl Resolver for Vault {
    fn note(&self, target: &str) -> Option<String> {
        (target == "trip.note").then(|| "notes/trip.note".to_string())
    }
    fn file(&self, target: &str) -> Option<String> {
        Some(format!("/cloud/files/{target}"))
    }
    fn href(&self, path: &str, sub: &str) -> String {
        format!("/notes/{path}?at={sub}")
    }
}

#[test]
fn links_go_through_the_resolver() {
    let r = render(
        "[t](trip.note#Day%201) [m](missing.note) ![c](cat.png) [w](https://x.org) [h](#top)",
        Flavour::Mdx,
        &Vault,
    )
    .unwrap();
    assert!(
        r.html
            .contains("href=\"/notes/notes/trip.note?at=Day%201\""),
        "{}",
        r.html
    );
    assert!(r.html.contains("href=\"missing.note\""));
    assert!(r.html.contains("src=\"/cloud/files/cat.png\""));
    assert!(r.html.contains("href=\"https://x.org\""));
    assert!(r.html.contains("href=\"#top\""));
    let found: Vec<_> = r
        .links
        .iter()
        .map(|l| (l.target.as_str(), l.embed, l.external))
        .collect();
    assert_eq!(
        found,
        [
            ("trip.note#Day%201", false, false),
            ("missing.note", false, false),
            ("cat.png", true, false),
            ("https://x.org", false, true),
            ("#top", false, false)
        ]
    );
}

#[test]
fn a_pass_can_add_attributes_to_the_elements_written() {
    let mut parsed = parse("Para ^abc\n\n- item", Flavour::Mdx).unwrap();
    parsed.attributes.insert(
        (0, "p".into()),
        vec![
            ("id".into(), "^abc".into()),
            ("data-line".into(), "0".into()),
        ],
    );
    // The list and its item start at the same offset; the tag tells them
    // apart.
    parsed.attributes.insert(
        (11, "li".into()),
        vec![
            ("class".into(), "is-task".into()),
            ("data-task".into(), "x".into()),
        ],
    );
    let r = parsed.render(&Plain);
    assert!(
        r.html.contains("<p id=\"^abc\" data-line=\"0\">"),
        "{}",
        r.html
    );
    assert!(
        r.html
            .contains("<ul><li data-task=\"x\" class=\"is-task\">"),
        "{}",
        r.html
    );
}

#[test]
fn reserved_names_written_by_the_author_are_refused_but_keep_their_text() {
    let r = mdx("<losos:wikilink target=\"x\">kept</losos:wikilink>");
    assert!(r.problems.iter().any(|p| p.message.contains("reserved")));
    assert!(r.html.contains("kept"));
}

#[test]
fn the_tree_is_json_with_positions() {
    let parsed = parse("# A\n\n<Callout type=\"tip\">\nb\n</Callout>", Flavour::Mdx).unwrap();
    let json = parsed.tree_json();
    assert_eq!(json["type"], "root");
    assert_eq!(json["children"][0]["type"], "heading");
    assert_eq!(json["children"][1]["type"], "mdxJsxFlowElement");
    assert_eq!(json["children"][1]["name"], "Callout");
    assert_eq!(json["children"][0]["position"]["start"]["line"], 1);
}

#[test]
fn a_date_is_words_in_the_documents_language_then_the_readers() {
    let doc = "<Date value=\"2026-10-28\" format=\"long\" />";
    assert!(mdx(doc).html.contains(">28 October 2026</time>"));
    let with_lang = format!("---\nlang: sk\n---\n{doc}");
    assert!(mdx(&with_lang).html.contains(">28. októbra 2026</time>"));
    let mut parsed = parse(doc, Flavour::Mdx).unwrap();
    parsed.lang = Some("de-AT".into());
    assert!(
        parsed
            .render(&Plain)
            .html
            .contains(">28. Oktober 2026</time>")
    );
    // The document's own language wins over the reader's.
    let mut parsed = parse(&with_lang, Flavour::Mdx).unwrap();
    parsed.lang = Some("de".into());
    assert!(
        parsed
            .render(&Plain)
            .html
            .contains(">28. októbra 2026</time>")
    );
}

#[test]
fn an_explicit_link_keeps_its_whole_address() {
    let doc = "see <https://example.com/a[^1]> now\n\n[^1]: Note\n";
    let html = Flavour::Md.render(doc, &Plain).unwrap().html;
    assert!(
        html.contains("href=\"https://example.com/a[^1]\""),
        "{html}"
    );
}
