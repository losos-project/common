//! A style sheet: colours and fonts are named once, as custom properties
//! (`--accent: #f97362`), and used by that name.

use super::rule::{Breach, DesignRule};

/// Reads one style sheet, a declaration at a time.
pub(crate) struct Style;

impl Style {
    pub(crate) fn check(text: &str) -> Vec<Breach> {
        let text = Self::without_comments(text);
        let mut line = 1;
        let mut breaches = Vec::new();
        // `@font-face` is where a font gets its name.
        let mut names_a_font = false;
        for part in text.split_inclusive([';', '{', '}']) {
            let starts = part.len() - part.trim_start().len();
            let at = line + part[..starts].matches('\n').count();
            line += part.matches('\n').count();
            let declared = part.trim().trim_end_matches([';', '}']);
            if part.ends_with('{') {
                names_a_font = part.contains("@font-face");
                continue;
            }
            let Some((property, value)) = declared.split_once(':') else {
                continue;
            };
            if property.trim_end().starts_with("--") {
                continue;
            }
            if Self::has_color(value) {
                let what = declared.trim().to_owned();
                breaches.push(Breach::new(DesignRule::FixedColor, at, what));
            }
            let quoted = value.contains(['"', '\'']);
            if property.trim() == "font-family" && quoted && !names_a_font {
                let what = declared.trim().to_owned();
                breaches.push(Breach::new(DesignRule::FixedFont, at, what));
            }
        }
        breaches
    }

    /// `text` with its comments blank, each on as many lines as before.
    fn without_comments(text: &str) -> String {
        let mut kept = String::with_capacity(text.len());
        let mut rest = text;
        while let Some((before, comment)) = rest.split_once("/*") {
            let (comment, after) = comment.split_once("*/").unwrap_or((comment, ""));
            kept.push_str(before);
            kept.extend(comment.matches('\n'));
            rest = after;
        }
        kept + rest
    }

    fn has_color(value: &str) -> bool {
        let is_hex = |word: &str| {
            word.strip_prefix('#').is_some_and(|digits| {
                matches!(digits.len(), 3 | 4 | 6 | 8)
                    && digits.chars().all(|digit| digit.is_ascii_hexdigit())
            })
        };
        let functions = ["rgb(", "rgba(", "hsl(", "hsla(", "oklch("];
        value
            .split([' ', ',', '(', ')', '\n', '\t'])
            .any(|word| is_hex(word) || matches!(word, "gray" | "grey"))
            || functions.iter().any(|name| {
                value.split(name).skip(1).any(|rest| {
                    rest.trim_start()
                        .starts_with(|first: char| first.is_ascii_digit())
                })
            })
    }
}
