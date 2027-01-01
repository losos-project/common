//! The patterns for a value that a name in front of it gives away.

use alloc::format;
use alloc::string::String;

use crate::rule::Rule;

impl Rule {
    /// The patterns whose group 1 is the name and whose next group is the
    /// value.
    pub(crate) fn named(self) -> Option<String> {
        let (name, quoted) = (Self::secret_name(), Self::quoted_value());
        let bare = r#"[^\s"',;&}\]]"#;
        Some(match self {
            // `password=…`, `"token": "…"`, `password: Some("…")`, and the
            // same inside a JSON string, where the quotes are escaped.
            Self::Named => {
                format!(
                    r#"(?i)\b({name})(?:\\*["'])?\s*(?:=>|[=:])\s*(?:Some\()?(?:{quoted}|({bare}+))"#
                )
            }
            // `--password …` on a command line. A `-` starts the next option.
            Self::Flag => format!(r"(?i)--({name})[ \t]+(?:{quoted}|([^\s\-]{bare}*))"),
            _ => return None,
        })
    }

    fn secret_name() -> &'static str {
        concat!(
            r"(?:[a-z0-9]+[_.-])*(?:password|passwd|passphrase|secret|token|",
            r"api[_-]?key|access[_-]?key|private[_-]?key|credentials?|signature|",
            r"session[_-]?(?:id|token|key)|sessionid)"
        )
    }

    /// A quoted value to its closing quote, or the end of the line when it
    /// was cut off.
    fn quoted_value() -> &'static str {
        r#"\\+"([^"\\\n]+)|"((?:[^"\\\n]|\\.)+)|'([^'\n]+)"#
    }
}
