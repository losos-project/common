//! Rule 5's one exception: a small crate that only calls a C library or a
//! system interface and offers what it does as safe functions. Its manifest
//! names what it calls.

use crate::member::Member;
use crate::rule::{Finding, Rule};
use crate::syntax::SyntaxCheck;

/// Checks a member that says what it calls.
pub(crate) struct CCrate;

impl CCrate {
    /// Drops the findings of unsafe code from a file of `member`, if it may
    /// hold any.
    pub(crate) fn allow(member: &Member, findings: &mut Vec<Finding>) {
        if member.calls().is_some() {
            findings.retain(|finding| finding.rule() != Rule::UnsafeCode);
        }
    }

    /// `sources` is the text of the member's Rust files. The exception has to
    /// say what is called, and goes when the last unsafe code does.
    pub(crate) fn check(member: &Member, sources: &[String]) -> Vec<Finding> {
        let what = match member.calls() {
            Some("") => "`unsafe` in [package.metadata.losos] does not say what the crate calls",
            Some(_) if !sources.iter().any(|text| Self::holds_unsafe(text)) => {
                "says under `unsafe` what it calls, but has no unsafe code"
            }
            Some(_) | None => return Vec::new(),
        };
        vec![Finding::new(Rule::UnsafeCode, what)]
    }

    fn holds_unsafe(text: &str) -> bool {
        syn::parse_file(text).is_ok_and(|file| {
            SyntaxCheck::check(&file, false)
                .iter()
                .any(|finding| finding.rule() == Rule::UnsafeCode)
        })
    }
}
