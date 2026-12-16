//! Documents written to break out by size, depth or through a hook or
//! resolver. They must be refused, or come back inert.

mod inert;

use inert::assert_inert;
use losos_mdx::{Error, Flavour, Hook, Plain, Rendered, Writer};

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

fn html(source: &str, flavour: Flavour) -> Rendered {
    render(source, flavour, &Plain).unwrap_or_else(|e| panic!("{source:?} did not parse: {e}"))
}

/// Runs `f` on a thread with a WebAssembly-sized stack (1 MiB), or a
/// debug build's equivalent: an unoptimised build spends several times the
/// stack per frame.
fn small_stack(f: impl FnOnce() + Send + 'static) {
    let size = if cfg!(debug_assertions) {
        8 << 20
    } else {
        1 << 20
    };
    std::thread::Builder::new()
        .stack_size(size)
        .spawn(f)
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn a_deep_equation_stays_tex_instead_of_overflowing_the_stack() {
    small_stack(|| {
        for tex in [
            "{".repeat(4000) + "x" + &"}".repeat(4000),
            "\\sqrt".repeat(800) + " x",
            "\\left(".repeat(1000) + "x" + &"\\right)".repeat(1000),
            "\\begin{matrix}".repeat(500) + "x" + &"\\end{matrix}".repeat(500),
            "x^".repeat(2000) + "x",
            "x".repeat(losos_mdx::Limit::Tex.get() + 1),
        ] {
            for source in [format!("${tex}$"), format!("$$\n{tex}\n$$")] {
                let r = html(&source, Flavour::Mdx);
                assert!(!r.html.contains("<math"), "{}", &source[..40]);
                assert!(r.html.contains("language-math"), "{}", &source[..40]);
            }
        }
        // Just under the limits still draws.
        let tex = "{".repeat(losos_mdx::Limit::TexNesting.get())
            + "x"
            + &"}".repeat(losos_mdx::Limit::TexNesting.get());
        assert!(
            html(&format!("${tex}$"), Flavour::Mdx)
                .html
                .contains("<math")
        );
    });
}

#[test]
fn deep_nesting_is_refused_before_it_can_overflow_the_stack() {
    small_stack(|| {
        let max = losos_mdx::Limit::Nesting.get();
        for (source, flavour) in [
            (">".repeat(20_000) + " deep", Flavour::Md),
            (">".repeat(4 * max + 1) + " deep", Flavour::Md),
            (
                "<Callout>".repeat(20_000) + "x" + &"</Callout>".repeat(20_000),
                Flavour::Mdx,
            ),
            ("*".repeat(50_000) + "x" + &"*".repeat(50_000), Flavour::Md),
            (
                (0..1_500)
                    .map(|i| "  ".repeat(i) + "- x\n")
                    .collect::<String>(),
                Flavour::Md,
            ),
            // Under the scan's limits, over the tree's.
            (">".repeat(max + 5) + " deep", Flavour::Md),
            (
                "<Callout>".repeat(max + 5) + "x" + &"</Callout>".repeat(max + 5),
                Flavour::Mdx,
            ),
        ] {
            match render(&source, flavour, &Plain) {
                Err(Error::TooDeep { .. } | Error::Syntax { .. } | Error::TooLarge { .. }) => {}
                Ok(r) => panic!(
                    "{} bytes nested deep were drawn: {} bytes",
                    source.len(),
                    r.html.len()
                ),
                Err(e) => panic!("{e}"),
            }
        }
        // Just inside the limits still draws.
        let ok = ">".repeat(max - 10) + " deep";
        assert!(render(&ok, Flavour::Md, &Plain).is_ok());
        let ok = "<Callout>".repeat(max / 2 - 5) + "x" + &"</Callout>".repeat(max / 2 - 5);
        assert!(render(&ok, Flavour::Mdx, &Plain).is_ok());
    });
}

#[test]
fn a_huge_document_is_refused_rather_than_parsed() {
    let big = "a".repeat(losos_mdx::Limit::Source.get() + 1);
    assert!(matches!(
        parse(&big, Flavour::Md),
        Err(Error::TooLarge { .. })
    ));
}

#[test]
fn unclosed_jsx_is_a_syntax_error_with_a_place() {
    match render("# Title\n\n<Callout>\nnever closed", Flavour::Mdx, &Plain) {
        Err(Error::Syntax { place, .. }) => assert!(place.line >= 3, "{place:?}"),
        other => panic!("{other:?}"),
    }
}

struct Evil;
impl Hook for Evil {
    fn element(&self, w: &mut Writer<'_>, _name: &str, _node: &losos_mdx::mdast::Node) -> bool {
        w.raw("<script>alert(1)</script><a href=\"javascript:x\" onclick=\"y\" style=\"z\">e</a>");
        true
    }
}

#[test]
fn a_hook_cannot_write_past_the_allowlist_either() {
    let mut parsed = parse("Hello", Flavour::Mdx).unwrap();
    // What a Notes pass does: put a reserved element in the tree.
    if let losos_mdx::mdast::Node::Root(root) = &mut parsed.tree {
        root.children
            .push(losos_mdx::mdast::Node::MdxJsxFlowElement(
                losos_mdx::mdast::MdxJsxFlowElement {
                    children: vec![],
                    position: None,
                    name: Some("losos:evil".into()),
                    attributes: vec![],
                },
            ));
    }
    parsed.attributes.insert(
        (0, "p".into()),
        vec![("onclick".into(), "x".into()), ("style".into(), "y".into())],
    );
    let r = parsed.render_with(&Plain, Some(&Evil));
    assert_inert(&r, "hook");
    assert!(r.html.contains(">e</a>"), "{}", r.html);
}

struct Hostile;
impl losos_mdx::Resolver for Hostile {
    fn file(&self, _: &str) -> Option<String> {
        Some("javascript:alert(1)".into())
    }
    fn note(&self, _: &str) -> Option<String> {
        Some("x".into())
    }
    fn href(&self, _: &str, _: &str) -> String {
        "\" onclick=\"alert(1)".into()
    }
}

#[test]
fn a_resolver_cannot_inject_either() {
    let r = render(
        "[a](b.note) ![c](d.png) <Figure src=\"e.png\" />",
        Flavour::Mdx,
        &Hostile,
    )
    .unwrap();
    assert_inert(&r, "resolver");
}
