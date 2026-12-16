//! What is hidden before a line leaves the journal.
//!
//! A service that logs a secret by mistake must not hand it to whoever
//! reads the logs page, downloads the lines or finds them in a problem
//! report. Every line goes through [`Redactor`] before it is filtered,
//! drawn or written out, so a search cannot find a secret by its letters
//! either. It errs towards hiding: a long run of hex that was only a
//! checksum is hidden too.

use crate::pattern::Patterns;
use regex::Captures;

/// Hides secrets in log lines.
#[derive(Debug, Clone)]
pub struct Redactor {
    patterns: Patterns,
    /// Values hidden wherever they appear, whatever they look like.
    literals: Vec<String>,
}

impl Default for Redactor {
    fn default() -> Self {
        Self::new()
    }
}

impl Redactor {
    /// A redactor with no values of its own to hide.
    #[must_use]
    pub fn new() -> Self {
        Self {
            patterns: Patterns::new(),
            literals: Vec::new(),
        }
    }

    /// This redactor, also hiding `literals` (a spare key) wherever they
    /// appear. Values shorter than eight characters are left out.
    #[must_use]
    pub fn with_secrets(&self, literals: impl IntoIterator<Item = String>) -> Self {
        Self {
            patterns: self.patterns.clone(),
            literals: literals
                .into_iter()
                .map(|s| s.trim().to_string())
                .filter(|s| s.len() >= 8)
                .collect(),
        }
    }

    /// What a hidden value is shown as.
    #[must_use]
    pub fn hidden() -> &'static str {
        "[hidden]"
    }

    /// `line` with its secrets replaced by [`Redactor::hidden`], and no
    /// escape sequences or control characters but tabs and newlines.
    #[must_use]
    pub fn line(&self, line: &str) -> String {
        let hidden = Self::hidden();
        let p = &self.patterns;
        let mut out = p.escape.replace_all(line, "").into_owned();
        out.retain(|c| !c.is_control() || c == '\t' || c == '\n');
        for literal in &self.literals {
            if out.contains(literal.as_str()) {
                out = out.replace(literal.as_str(), hidden);
            }
        }
        let out = p.pem.replace_all(&out, hidden);
        let out = p.cookie.replace_all(&out, format!("$1$2{hidden}"));
        let hay: &str = &out;
        let out = p
            .scheme
            .replace_all(hay, |c: &Captures<'_>| Self::scheme(hay, c));
        let out = p.prefixed.replace_all(&out, format!("$1{hidden}"));
        let out = p.userinfo.replace_all(&out, format!("${{1}}{hidden}@"));
        let out = p.named.replace_all(&out, |c: &Captures<'_>| {
            if c[3].starts_with(hidden) {
                c[0].to_string()
            } else {
                format!("{}{}{hidden}", &c[1], &c[2])
            }
        });
        let out = p.jwt.replace_all(&out, hidden);
        let out = p.hex.replace_all(&out, hidden);
        let out = p.base64.replace_all(&out, |c: &Captures<'_>| {
            let s = &c[0];
            let upper = s.bytes().any(|b| b.is_ascii_uppercase());
            let lower = s.bytes().any(|b| b.is_ascii_lowercase());
            let digit = s.bytes().any(|b| b.is_ascii_digit());
            if upper && lower && digit {
                hidden.to_string()
            } else {
                s.to_string()
            }
        });
        out.into_owned()
    }

    /// An Authorization-like match in `hay`, hidden unless it is a word or
    /// a pair of `key=value` fields.
    fn scheme(hay: &str, c: &Captures<'_>) -> String {
        // "token rotation" is a word; a value has a digit or a symbol.
        let value = &c[3];
        let whole = c.get(0).map_or(0..0, |m| m.range());
        // `plugin=basic routes=12` is two fields of a log line, not a
        // header: the scheme is a value, the "credential" a key.
        let a_value = hay[..whole.start].ends_with('=');
        let a_key = hay[whole.end..].starts_with(['=', ':'])
            || value.trim_end_matches('=').contains('=')
            || (value.ends_with('=') && hay[whole.end..].starts_with(char::is_alphanumeric));
        let a_word = c[1].eq_ignore_ascii_case("token") && value.chars().all(char::is_alphabetic);
        if a_value || a_key || a_word {
            c[0].to_string()
        } else {
            format!("{}{}{}", &c[1], &c[2], Self::hidden())
        }
    }
}
