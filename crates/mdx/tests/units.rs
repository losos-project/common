//! The small pieces on their own: equations' nesting, dates in words,
//! wikilink parts, and an address that swallowed its footnote.

use losos_mdx::notes::LinkParts;
use losos_mdx::{Equation, Flavour, Lang, Plain};

fn date(value: &str, long: bool, tag: &str) -> String {
    Lang::from_tag(tag).format_date(value, long)
}

#[test]
fn nesting_counts_braces_environments_and_runs() {
    assert_eq!(Equation::nesting("x^2"), 0);
    assert_eq!(Equation::nesting("\\frac{a}{b}"), 1);
    assert_eq!(Equation::nesting("{{{x}}}"), 3);
    assert_eq!(Equation::nesting("\\left( \\left( x \\right) \\right)"), 2);
    assert_eq!(Equation::nesting("\\sqrt\\sqrt\\sqrt x"), 3);
    assert_eq!(Equation::nesting("\\alpha + \\beta"), 1);
}

#[test]
fn dates_in_each_language() {
    assert_eq!(date("2026-08-14", false, "en"), "14 Aug 2026");
    assert_eq!(date("2026-08-14", true, "en-GB"), "14 August 2026");
    assert_eq!(date("2026-08-04", false, "sk"), "4. 8. 2026");
    assert_eq!(date("2026-10-28", true, "sk"), "28. októbra 2026");
    assert_eq!(date("2026-03-04", false, "de-AT"), "04.03.2026");
    assert_eq!(date("2026-03-04", true, "de"), "4. März 2026");
    assert_eq!(date("2026-03-04", true, "fr"), "4 March 2026");
}

#[test]
fn a_date_that_does_not_exist_stays_as_written() {
    assert_eq!(date("2026-02-29", true, "en"), "2026-02-29");
    assert_eq!(date("2024-02-29", true, "en"), "29 February 2024");
    assert_eq!(date("2026-13-01", true, "en"), "2026-13-01");
    assert_eq!(date("2026-00-10", true, "en"), "2026-00-10");
    assert_eq!(date("26-01-01", true, "en"), "26-01-01");
}

#[test]
fn link_parts() {
    let l = LinkParts::parse("Note#Part one#Two|shown");
    assert_eq!(
        (l.target.as_str(), l.sub.as_str(), l.alias.as_deref()),
        ("Note", "Part one Two", Some("shown"))
    );
    let l = LinkParts::parse("a\\|b");
    assert_eq!((l.target.as_str(), l.alias.as_deref()), ("a", Some("b")));
    assert_eq!(LinkParts::parse("#^blk").shown(), "blk");
    assert_eq!(LinkParts::parse("N#^blk").shown(), "N > blk");
}

#[test]
fn an_address_gives_its_footnote_back() {
    let doc = "see https://losos.dasmat.us[^1] now\n\n[^1]: Handbook\n";
    let html = Flavour::Mdx.render(doc, &Plain).unwrap().html;
    assert!(html.contains("href=\"https://losos.dasmat.us\""), "{html}");
    assert!(html.contains(">https://losos.dasmat.us</a>"), "{html}");
    assert!(html.contains("fn-1"), "{html}");
    assert!(html.contains("</sup> now"), "{html}");
}

#[test]
fn an_undefined_note_is_left_alone() {
    let doc = "see https://losos.dasmat.us[^x]\n";
    let html = Flavour::Mdx.render(doc, &Plain).unwrap().html;
    assert!(!html.contains("fn-"), "{html}");
}
