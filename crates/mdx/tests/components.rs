//! What a document becomes: every component, and its props checked.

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
fn every_component_draws() {
    let doc = r#"
<TableOfContents title="Contents" />

# One

<Callout type="tip" title="Hint">Body</Callout>

<Details summary="More" open>Hidden</Details>

<Columns>
<Column>Left</Column>
<Column>Right</Column>
</Columns>

<Tabs>
<Tab label="First">A</Tab>
</Tabs>

<Figure src="cat.png" alt="A cat" caption="Our cat" />

<Embed href="https://example.org" title="Example" />

<Slide layout="title">Hello</Slide>

<Notes>Say hello.</Notes>

<PageBreak />

<Header>Trip plan</Header>
<Footer>Page <PageNumber /></Footer>

<Table caption="Budget">
<Row header><Cell>Item</Cell><Cell align="right">EUR</Cell></Row>
<Row><Cell colSpan="2">Cabin</Cell></Row>
</Table>

Ask <Mention login="eva" /> by <Date value="2026-08-14" format="long" />, see <Comment text="Which cabin?" author="eva" date="2026-10-28">the cabin</Comment>.

<Equation tex="e = mc^2" />

<Chart src="budget.sheet" range="A1:B5" type="pie" title="Where it goes" />

Press <kbd>Ctrl</kbd>, H<sub>2</sub>O, x<sup>2</sup>, <u>under</u>, <mark>marked</mark>, <s>struck</s>, <small>small</small>, <abbr title="LosOS">L</abbr><br />.
"#;
    let r = mdx(doc);
    assert!(r.problems.is_empty(), "{:?}", r.problems);
    for want in [
        "<nav class=\"mdx-toc\"><p class=\"mdx-toc-title\">Contents</p><ol><li><a href=\"#one\"",
        "class=\"callout callout-tip\"",
        "<p class=\"callout-title\">Hint</p>",
        "<details open=\"\" class=\"mdx-details\"><summary>More</summary>",
        "<div class=\"mdx-columns\"><div class=\"mdx-column\">",
        "<section data-label=\"First\" class=\"mdx-tab\">",
        "<figure id=\"figure-1\" class=\"mdx-figure mdx-figure-figure\"><img src=\"cat.png\" alt=\"A cat\"><figcaption><span class=\"mdx-caption-label\">Figure 1:</span> Our cat</figcaption></figure>",
        "class=\"mdx-embed\"",
        "<section data-layout=\"title\" class=\"mdx-slide\">",
        "<aside class=\"mdx-speaker-notes\">",
        "<div class=\"page-break\"></div>",
        "<header class=\"mdx-page-header\">",
        "<span class=\"mdx-page-number\"></span>",
        "<table id=\"table-1\" class=\"mdx-table\"><caption><span class=\"mdx-caption-label\">Table 1:</span> Budget</caption><tbody><tr><th>Item</th><th align=\"right\">EUR</th></tr>",
        "<td colspan=\"2\">Cabin</td>",
        "<span class=\"mdx-mention\" data-login=\"eva\">@eva</span>",
        "<time datetime=\"2026-08-14\" data-format=\"long\" class=\"mdx-date\">14 August 2026</time>",
        "<span data-comment=\"Which cabin?\" data-author=\"eva\" data-date=\"2026-10-28\" class=\"mdx-comment\">the cabin</span>",
        "<math display=\"block\"><semantics><mrow><mi>e</mi><mo>=</mo>",
        "<figure data-src=\"budget.sheet\" data-type=\"pie\" data-range=\"A1:B5\" id=\"figure-2\" class=\"mdx-chart\"><figcaption><span class=\"mdx-caption-label\">Figure 2:</span> Where it goes</figcaption></figure>",
        "<kbd>Ctrl</kbd>",
        "<sub>2</sub>",
        "<u>under</u>",
        "<abbr title=\"LosOS\">L</abbr><br>",
    ] {
        assert!(r.html.contains(want), "missing {want}\nin {}", r.html);
    }
    assert!(!r.html.contains("<p></p>"), "{}", r.html);
}

#[test]
fn props_are_checked() {
    for (doc, message) in [
        ("<Callout type=\"danger\">x</Callout>", "type is one of"),
        ("<Cell colSpan=\"0\">x</Cell>", "a whole number"),
        ("<Date value=\"14.8.2026\" />", "YYYY-MM-DD"),
        ("<Figure alt=\"x\" />", "needs a src or something inside it"),
        ("<Details open=\"yes\">x</Details>", "takes no value"),
        ("<Tab>x</Tab>", "needs label"),
    ] {
        let r = mdx(doc);
        assert!(
            r.problems.iter().any(|p| p.message.contains(message)),
            "{doc}: {:?}",
            r.problems
        );
    }
}
