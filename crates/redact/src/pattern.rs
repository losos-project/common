//! The regular expression of each rule.

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;

use regex::Regex;

use crate::{Source, rule::Rule};

impl Rule {
    pub(crate) fn regex(self, source: Source) -> Regex {
        Regex::new(&self.pattern(source)).expect("every pattern is valid")
    }

    fn pattern(self, source: Source) -> String {
        self.fixed_token()
            .or_else(|| self.fixed_personal())
            .map(str::to_owned)
            .or_else(|| self.named())
            .unwrap_or_else(|| self.written(source))
    }

    /// The patterns that differ with the source: OCR forgives a separator
    /// that is missing, a `?`, and a letter where a symbol was.
    fn written(self, source: Source) -> String {
        let ocr = source.forgiving();
        match self {
            Self::Prefixed => {
                let (head, tail) = if ocr {
                    ("", "[ _\\-]?")
                } else {
                    ("[_\\-]", "")
                };
                format!(
                    r"\b(?P<head>(?:gh[pousr]|github_pat|glpat|xox[abeprs]|sk|pk|rk|hf|npm|pypi|shp(?:at|ss|ca|pa)|dop_v1){head})(?P<tail>{tail}[A-Za-z0-9_\-]{{16,}})"
                )
            }
            Self::Onion => {
                let unread = if ocr { "?" } else { "" };
                format!(r"(?i)\b[a-z0-9{unread}]{{16,60}}\.onion\b")
            }
            _ => {
                // No `\b` in front on a screen: OCR reads `root@203.0.113.42`
                // as `roote203.0.113.42`.
                let before = if ocr { r"\d." } else { r"\w." };
                format!(r"(?:^|[^{before}])((?:\d{{1,3}}\.){{3}}\d{{1,3}})(?:$|[^\d.])")
            }
        }
    }
}
