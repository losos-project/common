//! Telling a random token from something written.

use alloc::vec::Vec;

/// What a character of a token is.
#[derive(Clone, Copy, Eq, PartialEq)]
enum Class {
    Upper,
    Lower,
    Digit,
}

impl Class {
    fn of(c: char) -> Option<Self> {
        match c {
            'A'..='Z' => Some(Self::Upper),
            'a'..='z' => Some(Self::Lower),
            '0'..='9' => Some(Self::Digit),
            _ => None,
        }
    }
}

/// The letters and digits of a token, and how often they change class.
struct Classes {
    all: Vec<Class>,
    switches: usize,
}

impl Classes {
    /// Separators are skipped, so a path's slashes don't look random.
    fn of(s: &str) -> Self {
        let all: Vec<Class> = s.chars().filter_map(Class::of).collect();
        let switches = all.windows(2).filter(|w| w[0] != w[1]).count();
        Self { all, switches }
    }

    fn has(&self, class: Class) -> bool {
        self.all.contains(&class)
    }

    /// Whether at least `tenths` tenths of the steps switch class.
    fn switching(&self, tenths: usize) -> bool {
        self.switches * 10 >= tenths * self.all.len().saturating_sub(1).max(1)
    }
}

/// A run of token characters.
pub(crate) struct Token<'a>(pub(crate) &'a str);

impl Token<'_> {
    /// Letters and digits that keep switching between upper case, lower case
    /// and digits, as base62 and base64 do and words, paths, dates and
    /// camelCase names don't. A run in one case needs a longer stretch with
    /// no separator before it counts, which leaves Nix store hashes, UUIDs
    /// and Git's 40-digit commit hashes alone.
    pub(crate) fn looks_random(&self) -> bool {
        let s = self.0;
        let unreadable = s.chars().filter(|&c| c == '?').count();
        // A line OCR could barely read, such as a private key's body.
        if s.len() >= 24 && unreadable * 8 >= s.len() {
            return true;
        }
        let whole = Classes::of(s);
        if !whole.has(Class::Digit) || !(whole.has(Class::Upper) || whole.has(Class::Lower)) {
            return false;
        }
        // Mixed case: random, or as long as a line of base64 and no name is.
        if whole.has(Class::Upper) && whole.has(Class::Lower) {
            return whole.all.len() >= 48 || (whole.all.len() >= 20 && whole.switching(4));
        }
        s.split(|c: char| !c.is_ascii_alphanumeric() && c != '?')
            .filter(|segment| segment.len() >= 40)
            .filter(|s| !(s.len() == 40 && s.chars().all(|c| c.is_ascii_hexdigit())))
            .any(|segment| Classes::of(segment).switching(2))
    }
}
