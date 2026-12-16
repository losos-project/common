//! What a document becomes: Markdown, front matter, code and maths.

use losos_mdx::{Flavour, Plain, Rendered};

/// The old free function, so the cases read as they did.
fn render(
    source: &str,
    flavour: Flavour,
    resolver: &dyn losos_mdx::Resolver,
) -> Result<losos_mdx::Rendered, losos_mdx::Error> {
    flavour.render(source, resolver)
}

fn mdx(source: &str) -> Rendered {
    render(source, Flavour::Mdx, &Plain).unwrap()
}

#[test]
fn flavour_follows_the_file_name() {
    for name in [
        "a.paper", "b.slides", "c.tmplt", "d.note", "e.mdx", "E.PAPER",
    ] {
        assert_eq!(Flavour::for_name(name), Some(Flavour::Mdx), "{name}");
    }
    assert_eq!(Flavour::for_name("f.md"), Some(Flavour::Md));
    assert_eq!(Flavour::for_name("g.sheet"), None);
    assert_eq!(Flavour::for_name("noext"), None);
}

#[test]
fn markdown_basics() {
    let r = mdx(
        "# Plan\n\nSome **bold**, *em*, ~~gone~~ and `code`.\n\n1. one\n2. two\n\n> quoted\n\n---\n",
    );
    assert_eq!(
        r.html,
        "<h1 id=\"plan\">Plan</h1><p>Some <strong>bold</strong>, <em>em</em>, <del>gone</del> and <code>code</code>.</p>\
         <ol><li>one</li><li>two</li></ol><blockquote><p>quoted</p></blockquote><hr>"
    );
    assert!(r.problems.is_empty(), "{:?}", r.problems);
}

#[test]
fn headings_get_unique_ids_and_lines() {
    let r = mdx("---\ntitle: x\n---\n# Žiar nad Hronom!\n\n## Notes\n\n## Notes\n");
    let ids: Vec<_> = r
        .headings
        .iter()
        .map(|h| (h.level, h.id.as_str(), h.line))
        .collect();
    assert_eq!(
        ids,
        [
            (1, "žiar-nad-hronom", 3),
            (2, "notes", 5),
            (2, "notes-1", 7)
        ]
    );
}

#[test]
fn front_matter_is_json_or_an_error() {
    let r = mdx("---\ntitle: Trip\ntags: [a, b]\n---\nx");
    assert_eq!(
        r.properties,
        Some(serde_json::json!({"title": "Trip", "tags": ["a", "b"]}))
    );
    let bad = mdx("---\n- just\n- a list\n---\nx");
    assert_eq!(bad.properties, None);
    assert_eq!(bad.properties_error.as_deref(), Some("- just\n- a list"));
    assert_eq!(mdx("---\n---\nx").properties, Some(serde_json::json!({})));
    assert_eq!(mdx("x").properties, None);
}

#[test]
fn tables_tasks_and_footnotes() {
    let r = mdx(
        "| a | b |\n|:-|-:|\n| 1 | 2 |\n\n- [x] done\n- [ ] todo\n\nSee[^n].\n\n[^n]: The note.",
    );
    assert!(
        r.html
            .contains("<th align=\"left\">a</th><th align=\"right\">b</th>"),
        "{}",
        r.html
    );
    assert!(r.html.contains("<ul class=\"contains-task-list\"><li class=\"task-list-item\"><span class=\"task-box\" data-checked=\"true\">\u{2611}</span> done</li>"));
    assert!(
        r.html
            .contains("<sup><a href=\"#fn-n\" id=\"fnref-n\" class=\"footnote-ref\"")
    );
    assert!(
        r.html
            .contains("<section class=\"footnotes\"><ol><li id=\"fn-n\"><p>The note.</p>")
    );
}

#[test]
fn code_stays_text() {
    let r = mdx("```Rust\nfn main() { <x> }\n```\n");
    assert!(
        r.html
            .contains("<pre><code class=\"language-rust\">fn main() { &lt;x&gt; }</code></pre>"),
        "{}",
        r.html
    );
}

#[test]
fn maths_is_mathml_with_its_tex_beside_it() {
    let r = mdx("$a<b$ and\n\n$$\n\\frac{1}{x^2}\n$$");
    assert!(r.problems.is_empty(), "{:?}", r.problems);
    // Drawn by the browser, no script: MathML Core, inline and as a block.
    assert!(r.html.contains("<math><semantics>"), "{}", r.html);
    assert!(r.html.contains("<math display=\"block\">"), "{}", r.html);
    assert!(r.html.contains("<mfrac>"), "{}", r.html);
    assert!(r.html.contains("<mo>&lt;</mo>"), "{}", r.html);
    // The TeX rides along for Pandoc and for copying.
    assert!(
        r.html
            .contains("<annotation encoding=\"application/x-tex\">a&lt;b</annotation>"),
        "{}",
        r.html
    );
    assert!(!r.html.contains("<code"), "{}", r.html);
}

#[test]
fn an_equation_math_core_cannot_read_stays_tex() {
    let r = mdx("$\\frac{1}{$\n\n<Equation tex=\"x^{\" />");
    assert!(r.problems.is_empty(), "{:?}", r.problems);
    assert!(
        r.html
            .contains("<code class=\"language-math math-inline\">\\frac{1}{</code>")
    );
    assert!(
        r.html
            .contains("<pre><code class=\"language-math math-display\">x^{</code></pre>")
    );
    // An unknown command keeps the rest of its equation.
    let r = mdx("$\\nosuchthing + x$");
    assert!(r.html.contains("<merror"), "{}", r.html);
    assert!(r.html.contains("<mi>x</mi>"), "{}", r.html);
}

#[test]
fn markdown_flavour_keeps_angle_brackets_and_braces_as_text() {
    let r = render("a < b and {c}", Flavour::Md, &Plain).unwrap();
    assert_eq!(r.html, "<p>a &lt; b and {c}</p>");
    assert!(r.problems.is_empty(), "{:?}", r.problems);
}
