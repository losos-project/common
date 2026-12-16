//! Documents written to break out. Every one must come back as inert HTML:
//! no script, no handler, no style, no frame or form, no script-scheme URL,
//! and no class the page's own layout uses.

mod inert;

use inert::assert_inert;
use losos_mdx::{Error, Flavour, Plain, Rendered};

/// The old free function, so the cases read as they did.
fn render(
    source: &str,
    flavour: Flavour,
    resolver: &dyn losos_mdx::Resolver,
) -> Result<losos_mdx::Rendered, losos_mdx::Error> {
    flavour.render(source, resolver)
}

fn html(source: &str, flavour: Flavour) -> Rendered {
    render(source, flavour, &Plain).unwrap_or_else(|e| panic!("{source:?} did not parse: {e}"))
}

const MARKDOWN_ATTACKS: &[&str] = &[
    "<script>alert(1)</script>",
    "<SCRIPT SRC=//evil></SCRIPT>",
    "<img src=x onerror=alert(1)>",
    "<img src=x OnErRoR=alert(1)>",
    "<a href=\"javascript:alert(1)\">x</a>",
    "<a href=\"JaVaScRiPt:alert(1)\">x</a>",
    "<a href=\"jav&#x09;ascript:alert(1)\">x</a>",
    "<a href=\" javascript:alert(1)\">x</a>",
    "<a href=\"vbscript:msgbox(1)\">x</a>",
    "<a href=\"data:text/html,<script>alert(1)</script>\">x</a>",
    "[x](javascript:alert(1))",
    "[x](JAVASCRIPT:alert(1))",
    "[x]: javascript:alert(1)\n\n[y][x]",
    "![x](javascript:alert(1))",
    "![x](data:image/svg+xml,<svg onload=alert(1)>)",
    "<div style=\"position:fixed;inset:0\">cover</div>",
    "<div class=\"fixed inset-0 z-50 bg-white\">cover</div>",
    "<iframe src=\"https://evil\"></iframe>",
    "<object data=\"x\"></object><embed src=\"x\">",
    "<form action=\"https://evil\"><input name=p type=password><button>go</button></form>",
    "<svg><script>alert(1)</script></svg>",
    "<svg onload=alert(1)>",
    "<math><mi xlink:href=\"javascript:alert(1)\">x</mi></math>",
    // MathML is allowed now, so its namespace tricks are tried too.
    "<math href=\"javascript:alert(1)\"><mi>x</mi></math>",
    "<math><mi onclick=\"alert(1)\" style=\"position:fixed\">x</mi></math>",
    "<math><mtext><table><mglyph><style><img src=x onerror=alert(1)>",
    "<math><mtext><h1><a><h6></a></h6><mglyph><svg><mtext><style><a title=\"</style><img src=x onerror=alert(1)>\"></style></h1>",
    "<math><annotation-xml encoding=\"text/html\"><img src=x onerror=alert(1)></annotation-xml></math>",
    "<math><annotation encoding=\"text/html\"><script>alert(1)</script></annotation></math>",
    "<math><maction actiontype=\"statusline#http://evil\"><mi>x</mi></maction></math>",
    "<math><mi mathvariant=\"expression(alert(1))\">x</mi></math>",
    "<math><semantics><mi>x</mi><annotation encoding=\"text/html\"><iframe src=//evil></iframe></annotation></semantics></math>",
    "$\\href{javascript:alert(1)}{x}$ and $\\style{position:fixed}{x}$",
    "<img src=\"https://ok/x.png\" srcset=\"javascript:alert(1)\">",
    "<style>body{display:none}</style>",
    "<link rel=stylesheet href=//evil><meta http-equiv=refresh content=0;url=//evil><base href=//evil>",
    "<details open ontoggle=alert(1)>x</details>",
    "<a href=\"#\" data-x=\"1\" data-ON-click=\"x\">x</a>",
    "<p id=\"x\" onmouseover=\"alert(1)\">x</p>",
    "<!-- <script>alert(1)</script> -->",
    "<noscript><p title=\"</noscript><img src=x onerror=alert(1)>\"></noscript>",
    "<table><tr><td background=\"javascript:alert(1)\">x</td></tr></table>",
    "`<script>` and ```\n<script>\n```",
];

#[test]
fn raw_html_in_markdown_comes_out_inert() {
    for attack in MARKDOWN_ATTACKS {
        assert_inert(&html(attack, Flavour::Md), attack);
    }
}

#[test]
fn the_same_attacks_in_mdx_come_out_inert() {
    for attack in MARKDOWN_ATTACKS {
        // Some are not valid MDX at all; a syntax error is a refusal too.
        if let Ok(r) = render(attack, Flavour::Mdx, &Plain) {
            assert_inert(&r, attack);
        }
    }
}

const MDX_ATTACKS: &[&str] = &[
    "{alert(1)}",
    "Text {fetch('//evil')} text",
    "import x from 'https://evil/x.js'",
    "export const a = alert(1)",
    "export default function Layout() {}",
    "<Callout {...window} />",
    "<Callout title={alert(1)} />",
    "<Callout onClick=\"alert(1)\">x</Callout>",
    "<Callout type=\"x onmouseover=alert(1)\">x</Callout>",
    "<Figure src=\"javascript:alert(1)\" />",
    "<Embed href=\"javascript:alert(1)\" />",
    "<Embed href=\"data:text/html,x\" title=\"x\" />",
    "<Chart src=\"javascript:alert(1)\" />",
    "<Mention login='\"><img src=x onerror=alert(1)>' onClick=\"x\" />",
    "<Script>alert(1)</Script>",
    "<script>alert(1)</script>",
    "<iframe src=\"https://evil\" />",
    "<div style=\"position:fixed\">x</div>",
    "<a href=\"javascript:alert(1)\">x</a>",
    "<img src=\"x\" onError=\"alert(1)\" />",
    "<u onClick=\"x\">u</u>",
    "<abbr title=\"x\" style=\"color:red\">a</abbr>",
    "<Cell colSpan=\"9999999\">x</Cell>",
    "<Date value=\"2026-01-01\\\" onload=\\\"x\" />",
    "<losos:wikilink target=\"x\" />",
    "<Tab label=\"x\" data-x=\"y\">x</Tab>",
];

#[test]
fn mdx_never_runs_and_never_lets_markup_through() {
    for attack in MDX_ATTACKS {
        match render(attack, Flavour::Mdx, &Plain) {
            Ok(r) => {
                assert_inert(&r, attack);
                assert!(
                    !r.problems.is_empty(),
                    "{attack:?} was refused silently: {}",
                    r.html
                );
            }
            Err(Error::Syntax { .. }) => {}
            Err(e) => panic!("{attack:?}: {e}"),
        }
    }
}

/// Odd but harmless: text that looks like markup, in a prop. It must come
/// out escaped, and needs no problem.
const ODD_BUT_HARMLESS: &[&str] = &[
    "<Figure src=\"x.png\" alt='\"><script>alert(1)</script>' />",
    "<Callout title='\" onmouseover=\"alert(1)'>x</Callout>",
    "<Mention login='\"><img src=x onerror=alert(1)>' />",
];

#[test]
fn markup_in_a_prop_is_text() {
    for doc in ODD_BUT_HARMLESS {
        let r = html(doc, Flavour::Mdx);
        assert_inert(&r, doc);
        assert!(r.problems.is_empty(), "{doc}: {:?}", r.problems);
    }
}

#[test]
fn a_refused_document_does_not_export() {
    let r = html("# Plan\n\n{alert(1)}", Flavour::Mdx);
    assert!(matches!(r.strict(), Err(Error::Refused(p)) if p.len() == 1));
    assert!(html("# Plan\n\nText.", Flavour::Mdx).strict().is_ok());
}
