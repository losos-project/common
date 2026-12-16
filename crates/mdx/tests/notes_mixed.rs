//! Notes beside MDX, hostile notes, and `.md` notes converted to `.note`.

use losos_mdx::notes::Note;
use losos_mdx::{Flavour, Resolver};

fn render_note(
    source: &str,
    flavour: Flavour,
    resolver: &dyn Resolver,
) -> Result<losos_mdx::Rendered, losos_mdx::Error> {
    Note::render(source, flavour, resolver)
}

fn to_note(source: &str) -> Result<String, losos_mdx::Error> {
    Note::from_markdown(source)
}

/// A vault of three notes and one picture.
struct Vault;
impl Resolver for Vault {
    fn note(&self, target: &str) -> Option<String> {
        let name = target.trim_end_matches(".md").trim_end_matches(".note");
        ["Home", "Tomatoes", "Pests/Aphids"]
            .iter()
            .find(|n| n.eq_ignore_ascii_case(name) || n.rsplit('/').next() == Some(name))
            .map(|n| format!("{n}.note"))
    }
    fn file(&self, target: &str) -> Option<String> {
        (target == "pic.png" || target == "song.mp3").then(|| format!("/files/{target}"))
    }
    fn href(&self, path: &str, sub: &str) -> String {
        if sub.is_empty() {
            format!("/n/{path}")
        } else {
            format!("/n/{path}#{sub}")
        }
    }
}

/// The HTML, without the `rel` the allowlist puts on every link, and with
/// each tag's attributes in the order they were written.
fn html(source: &str, flavour: Flavour) -> String {
    let h = render_note(source, flavour, &Vault)
        .unwrap()
        .html
        .replace(" rel=\"noopener noreferrer\"", "");
    h.replace(
        r#"<li data-task="x" class="task-list-item">"#,
        r#"<li class="task-list-item" data-task="x">"#,
    )
    .replace(
        r#"<li data-task=" " class="task-list-item">"#,
        r#"<li class="task-list-item" data-task=" ">"#,
    )
    .replace(
        r#"<li data-task="/" class="task-list-item">"#,
        r#"<li class="task-list-item" data-task="/">"#,
    )
    .replace(
        r#"<aside data-callout="tip" class="callout callout-tip">"#,
        r#"<aside class="callout callout-tip" data-callout="tip">"#,
    )
}

/// No tag in the HTML carries an event handler or a script URL.
fn inert(h: &str) -> bool {
    h.split('<').skip(1).all(|t| {
        let tag = t.split('>').next().unwrap_or_default().to_lowercase();
        // Attribute names: words outside quotes, before an `=`.
        let mut names = Vec::new();
        let (mut quoted, mut word) = (false, String::new());
        for c in tag.chars() {
            match c {
                '"' => quoted = !quoted,
                '=' if !quoted => names.push(std::mem::take(&mut word)),
                c if c.is_whitespace() && !quoted => word.clear(),
                c if !quoted => word.push(c),
                _ => {}
            }
        }
        !tag.starts_with("script")
            && !tag.contains("javascript:")
            && !names.iter().any(|a| a.starts_with("on"))
    })
}

#[test]
fn mdx_components_sit_beside_obsidian_syntax() {
    let h = html(
        "<Callout type=\"tip\" title=\"Beds\">\n  See [[Home]] and #tag\n</Callout>\n\n<Details summary=\"More\">\n==x==\n</Details>",
        Flavour::Mdx,
    );
    assert!(h.contains(r#"<aside class="callout callout-tip" data-callout="tip"><p class="callout-title">Beds</p>"#), "{h}");
    assert!(
        h.contains(r#"data-note-path="Home.note""#) && h.contains(r#"class="tag""#),
        "{h}"
    );
    assert!(
        h.contains(
            "<details class=\"mdx-details\"><summary>More</summary><p><mark>x</mark></p></details>"
        ),
        "{h}"
    );
}

#[test]
fn an_author_cannot_write_the_reserved_elements() {
    let r = render_note("<losos:wikilink link=\"javascript:alert(1)\" /> <losos:callout kind=\"x\">y</losos:callout>", Flavour::Mdx, &Vault).unwrap();
    assert!(
        !r.html.contains("wikilink") && !r.html.contains("callout"),
        "{}",
        r.html
    );
    assert_eq!(r.problems.len(), 2, "{:?}", r.problems);
}

#[test]
fn hostile_links_stay_inert() {
    for src in [
        "[[\" onclick=\"alert(1)]]",
        "![[x.png\" onerror=\"alert(1)|1]]",
        "#tag\"><script>alert(1)</script>",
        "> [!x\" onclick=\"y] t",
        "<script>alert(1)</script> [[a<b>]]",
    ] {
        for flavour in [Flavour::Md, Flavour::Mdx] {
            let Ok(r) = render_note(src, flavour, &Vault) else {
                continue;
            };
            assert!(inert(&r.html), "{src}: {}", r.html);
        }
    }
}

#[test]
fn a_md_note_converts_to_one_that_reads_the_same() {
    let md = "---\ntitle: T\n---\n# T {draft}\n\nA <b>bold</b> claim, a <br> and <https://x.org>.\n\n<!-- later -->\n\n    indented {code}\n\n[[Home]] ==mark== #tag\n\n> [!tip] Hint\n> body\n";
    let note = to_note(md).unwrap();
    assert!(
        note.contains("# T \\{draft\\}")
            && note.contains("%% later %%")
            && note.contains("```\nindented {code}\n```"),
        "{note}"
    );
    // What a reader sees stays, minus the raw HTML's markup.
    let before = render_note(md, Flavour::Md, &Vault).unwrap();
    let after = render_note(&note, Flavour::Mdx, &Vault).unwrap();
    assert!(after.problems.is_empty(), "{:?}", after.problems);
    assert_eq!(before.headings, after.headings);
    assert_eq!(before.links, after.links);
    assert_eq!(before.properties, after.properties);
}

#[test]
fn a_note_that_will_not_convert_says_where() {
    let e = to_note(&"x".repeat(losos_mdx::Limit::Source.get() + 1)).unwrap_err();
    assert!(matches!(e, losos_mdx::Error::TooLarge { .. }));
}
