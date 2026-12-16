//! Pages: what a page may not do.

use losos_mdx::page::Registry;

const REGISTRY: &str = r#"{
  "pages": {
    "overview": {
      "title": "Overview",
      "path": "/",
      "blocks": {
        "BoxName": { "about": "The name" },
        "Apps": {
          "props": {
            "title": { "type": "text" },
            "size": { "type": "choice", "values": ["small", "large"] },
            "columns": { "type": "number" },
            "compact": { "type": "flag" },
            "more": { "type": "url" }
          }
        },
        "Section": { "children": true, "props": { "label": { "type": "text", "required": true } } }
      }
    }
  }
}"#;

fn page(source: &str) -> losos_mdx::Rendered {
    let registry = Registry::from_json(REGISTRY).unwrap();
    registry.page("overview").unwrap().render(source).unwrap()
}

fn messages(r: &losos_mdx::Rendered) -> Vec<String> {
    r.problems.iter().map(|p| p.message.clone()).collect()
}

#[test]
fn a_block_inside_a_sentence_is_refused() {
    let r = page("Look: <Apps /> here\n");
    assert!(
        messages(&r)
            .iter()
            .any(|m| m.contains("goes on a line of its own"))
    );
    assert!(!r.html.contains("losos-block"), "{}", r.html);
}

#[test]
fn blocks_go_inside_document_components() {
    let r = page(
        "<Columns>\n<Column>\n<Apps />\n</Column>\n<Column>\n<BoxName />\n</Column>\n</Columns>\n",
    );
    assert!(r.problems.is_empty(), "{:?}", r.problems);
    assert!(
        r.html.contains(
            "<div class=\"mdx-columns\"><div class=\"mdx-column\"><losos-block data-block=\"Apps\""
        ),
        "{}",
        r.html
    );
}

#[test]
fn an_author_cannot_write_the_placeholder_or_an_unknown_element() {
    let r = page(
        "<losos-block data-block=\"Apps\">x</losos-block>\n\n<Widget />\n\n<losos:block block=\"Apps\" />\n\n<script>alert(1)</script>\n",
    );
    let m = messages(&r);
    assert!(
        m.iter().any(|m| m.contains("<losos-block> is not a block")),
        "{m:?}"
    );
    assert!(
        m.iter().any(|m| m.contains("<Widget> is not a block")),
        "{m:?}"
    );
    assert!(m.iter().any(|m| m.contains("reserved for LosOS")), "{m:?}");
    assert!(!r.html.contains("losos-block"), "{}", r.html);
    assert!(!r.html.contains("<script"), "{}", r.html);
}

#[test]
fn imports_exports_and_expressions_are_refused() {
    let r = page("import x from \"y\"\n\nexport const a = 1\n\n{alert(1)}\n\n<Apps />\n");
    let m = messages(&r);
    assert!(
        m.iter().filter(|m| m.contains("import and export")).count() >= 2,
        "{m:?}"
    );
    assert!(
        m.iter().any(|m| m.contains("expressions in braces")),
        "{m:?}"
    );
}

#[test]
fn the_registry_refuses_names_that_are_not_plain() {
    assert!(Registry::from_json(r#"{"pages":{"Bad Page":{"title":"x"}}}"#).is_err());
    assert!(
        Registry::from_json(r#"{"pages":{"a":{"title":"x","blocks":{"Callout":{}}}}}"#)
            .unwrap_err()
            .contains("document component")
    );
    assert!(Registry::from_json(r#"{"pages":{"a":{"title":"x","blocks":{"lower":{}}}}}"#).is_err());
    assert!(Registry::from_json(r#"{"pages":{"settings.storage":{"title":"x"}}}"#).is_ok());
    assert!(Registry::from_json(r#"{"pages":{"settings/storage":{"title":"x"}}}"#).is_err());
    assert!(Registry::from_json(r#"{"pages":{"a..b":{"title":"x"}}}"#).is_err());
}

#[test]
fn a_button_is_a_plain_link_with_our_classes() {
    let r = page(
        "<Button href=\"/storage\" variant=\"secondary\">Open storage</Button>\n\nOr <Button href=\"https://example.com\" size=\"sm\">a site</Button> inline.\n\n<Button href=\"javascript:alert(1)\">x</Button>\n",
    );
    assert!(r.html.contains("<p><a href=\"/storage\" class=\"mdx-button mdx-button-secondary mdx-button-md\" rel=\"noopener noreferrer\">Open storage</a></p>"), "{}", r.html);
    assert!(r.html.contains("<a href=\"https://example.com\" class=\"mdx-button mdx-button-primary mdx-button-sm\" rel=\"noopener noreferrer\">a site</a> inline."), "{}", r.html);
    assert!(!r.html.contains("javascript"), "{}", r.html);
    assert!(
        messages(&r)
            .iter()
            .any(|m| m.contains("not a link a page may follow"))
    );
    let r = page("<Button href=\"/x\" variant=\"destructive\" onClick=\"x\">y</Button>\n");
    let m = messages(&r);
    assert!(m.iter().any(|m| m.contains("variant is one of")), "{m:?}");
    assert!(m.iter().any(|m| m.contains("has no prop onClick")), "{m:?}");
    assert!(!r.html.contains("onclick"), "{}", r.html);
}
