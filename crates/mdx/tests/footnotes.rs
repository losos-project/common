//! Footnotes "pod čiarou": one note per citation, numbered through the
//! document, written at the end for a screen and in place for paper,
//! whose layout moves each to the foot of its page.

use losos_mdx::{Flavour, Plain};

/// A document as the cases write it.
struct Doc<'s>(&'s str);

impl Doc<'_> {
    /// The HTML for a screen.
    fn screen(&self) -> String {
        Flavour::Mdx.render(self.0, &Plain).expect("reads").html
    }

    /// The HTML for paper.
    fn paged(&self) -> String {
        Flavour::Mdx
            .parse(self.0)
            .expect("reads")
            .render_paged(&Plain)
            .html
    }
}

#[test]
fn citations_are_numbered_in_reading_order() {
    let out = Doc("One[^b], two[^a].\n\n[^a]: Alpha.\n\n[^b]: Beta.\n").screen();
    let first = out.find("href=\"#fn-1\"").expect("first call");
    let second = out.find("href=\"#fn-2\"").expect("second call");
    assert!(first < second, "{out}");
    assert!(out.contains("<li id=\"fn-1\"><p>Beta.</p>"), "{out}");
    assert!(out.contains("<li id=\"fn-2\"><p>Alpha.</p>"), "{out}");
}

#[test]
fn a_source_cited_twice_is_two_notes_with_the_same_text() {
    let out = Doc("First[^s] and again[^s].\n\n[^s]: Novák, J. Kniha. 2020.\n").screen();
    assert!(out.contains("id=\"fnref-1\""), "{out}");
    assert!(out.contains("id=\"fnref-2\""), "{out}");
    assert_eq!(out.matches("Novák, J. Kniha. 2020.").count(), 2, "{out}");
}

#[test]
fn paper_gets_each_note_in_place() {
    let out = Doc("Text[^n] more.\n\n[^n]: The *source*.\n").paged();
    assert!(
        out.contains(
            "Text<span class=\"footnote-text\" id=\"fn-1\">The <em>source</em>.</span> more."
        ),
        "{out}"
    );
    assert!(!out.contains("class=\"footnotes\""), "{out}");
    assert!(!out.contains("footnote-ref"), "{out}");
}

#[test]
fn a_note_of_two_paragraphs_stays_on_one_line_in_place() {
    let out = Doc("A[^n]\n\n[^n]: One.\n\n    Two.\n").paged();
    assert!(out.contains("id=\"fn-1\">One. Two.</span>"), "{out}");
}

#[test]
fn a_citation_inside_a_note_and_an_unknown_one_stay_text() {
    let out = Doc("A[^n] B[^x]\n\n[^n]: See[^n].\n").paged();
    assert!(out.contains("See[^n].</span>"), "{out}");
    assert!(out.contains("B[^x]"), "{out}");
    assert_eq!(out.matches("footnote-text").count(), 1, "{out}");
}
