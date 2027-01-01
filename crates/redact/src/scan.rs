//! What each rule takes from a match: the value, not always the label.

use core::ops::Range;

use regex::Regex;

use crate::{Kind, Source, random::Token, rule::Plain, rule::Rule, sink::Sink};

/// How much of a text a rule may take.
enum Limit {
    /// A labelled value, which runs to the end of the line.
    Value,
}

impl Limit {
    fn bytes(self) -> usize {
        match self {
            Self::Value => 160,
        }
    }
}

impl Rule {
    /// Puts every secret `re` finds in `text` into `sink`.
    pub(crate) fn scan(self, re: &Regex, source: Source, text: &str, sink: &mut Sink<'_>) {
        if let Some(plain) = self.plain() {
            return self.scan_plain(&plain, re, text, sink);
        }
        match self {
            Self::Labelled => Self::scan_labelled(re, text, sink),
            Self::Scheme => Self::scan_scheme(re, text, sink),
            Self::Named | Self::Flag => Self::scan_named(re, text, sink),
            _ => self.scan_prefixed(re, source, text, sink),
        }
    }

    fn scan_plain(self, plain: &Plain, re: &Regex, text: &str, sink: &mut Sink<'_>) {
        for c in re.captures_iter(text) {
            let Some(m) = c.get(plain.group) else {
                continue;
            };
            if plain.check.passes(m.as_str()) && !(self.fallback() && sink.claimed(&m.range())) {
                sink.push(m.range(), plain.kind);
            }
        }
    }

    fn scan_labelled(re: &Regex, text: &str, sink: &mut Sink<'_>) {
        for c in re.captures_iter(text) {
            let (Some(whole), Some(value)) = (c.get(0), c.get(1)) else {
                continue;
            };
            let end = (value.start() + Limit::Value.bytes()).min(value.end());
            let kind = Kind::of_label(&text[whole.start()..value.start()]);
            sink.push(value.start()..text.floor_char_boundary(end), kind);
        }
    }

    fn scan_named(re: &Regex, text: &str, sink: &mut Sink<'_>) {
        for c in re.captures_iter(text) {
            // One group for each way the value may be quoted.
            let value = c.iter().skip(2).flatten().next();
            if let (Some(label), Some(value)) = (c.get(1), value) {
                sink.push(value.range(), Kind::of_label(label.as_str()));
            }
        }
    }

    fn scan_scheme(re: &Regex, text: &str, sink: &mut Sink<'_>) {
        for c in re.captures_iter(text) {
            let (Some(whole), Some(value)) = (c.get(0), c.get(3)) else {
                continue;
            };
            if Self::is_credential(&c[1], value.as_str(), &whole.range(), text) {
                sink.push(value.range(), Kind::Key);
            }
        }
    }

    /// Whether `scheme value` is a header's credentials and not two words
    /// or fields of a line.
    fn is_credential(scheme: &str, value: &str, whole: &Range<usize>, text: &str) -> bool {
        let after = &text[whole.end..];
        // `plugin=basic routes=12`: the scheme is a value, the "credential"
        // a key.
        let a_value = text[..whole.start].ends_with('=');
        let a_key = after.starts_with(['=', ':'])
            || value.trim_end_matches('=').contains('=')
            || (value.ends_with('=') && after.starts_with(char::is_alphanumeric));
        // "token rotation" is a word; a value has a digit or a symbol.
        let a_word = scheme.eq_ignore_ascii_case("token") && value.chars().all(char::is_alphabetic);
        !(a_value || a_key || a_word)
    }

    /// A prefixed token: a log shows its prefix and hides the rest, a screen
    /// hides it all. A log also wants the rest to look random, since a name
    /// such as `npm_config_registry_url` is not a token.
    fn scan_prefixed(self, re: &Regex, source: Source, text: &str, sink: &mut Sink<'_>) {
        for c in re.captures_iter(text) {
            let (Some(whole), Some(tail)) = (c.get(0), c.name("tail")) else {
                continue;
            };
            let unlikely = self == Self::Prefixed
                && !source.forgiving()
                && !Token(tail.as_str()).looks_random();
            if unlikely {
                continue;
            }
            let range = if source.shows_labels() { tail } else { whole };
            sink.push(range.range(), Kind::Key);
        }
    }
}
