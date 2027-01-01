//! Scripts and style sheets.

use crate::design::rule::DesignRule;
use crate::design::script::{Dialect, Script};
use crate::design::{settings::Settings, style::Style};

fn script(text: &str, dialect: Dialect) -> Vec<(DesignRule, usize)> {
    Script::check(text, dialect, &Settings::default())
        .iter()
        .map(|breach| (breach.rule(), breach.line()))
        .collect()
}

#[test]
fn strings_are_read_and_comments_are_not() {
    let text = "// see 'https://a.org'\n/* \"/tmp\"\n */\nconst at = `https://a.org/${id}`;\n\
                const it = 'it\\'s', home = \"/home\";";
    assert_eq!(
        script(text, Dialect::JavaScript),
        [
            (DesignRule::HardcodedAddress, 4),
            (DesignRule::HardcodedPath, 5)
        ]
    );
}

#[test]
fn a_regular_expressions_quote_ends_with_its_line() {
    let text = "const quote = /['\"]/;\nopen('/tmp');";
    assert_eq!(
        script(text, Dialect::JavaScript),
        [(DesignRule::HardcodedPath, 2)]
    );
}

#[test]
fn python_has_its_own_comments() {
    let text = "#!/usr/bin/env python3\n\"\"\"Reads \"/etc/a\".\"\"\"\n# '/tmp'\nopen(\"/run/a\")";
    assert_eq!(
        script(text, Dialect::Python),
        [(DesignRule::HardcodedPath, 4)]
    );
}

#[test]
fn a_style_names_its_colours_and_fonts_once() {
    let text = "@font-face { font-family: 'Hack'; }\n:root { --ink: #0a0e12; }\n/* #fff */\n.a:hover {\n  color: #fff;\n  \
                background: rgb(1 2 3);\n  color: var(--ink);\n  font-family: 'Inter';\n}";
    let found: Vec<_> = Style::check(text)
        .iter()
        .map(|breach| (breach.rule(), breach.line()))
        .collect();
    assert_eq!(
        found,
        [
            (DesignRule::FixedColor, 5),
            (DesignRule::FixedColor, 6),
            (DesignRule::FixedFont, 8)
        ]
    );
}
