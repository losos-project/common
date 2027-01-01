//! What a report does with a piece of text: normalise it into a
//! fingerprint, cut it short, quote it.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use losos_redact::{Redactor, Source};

use crate::redact::Private;

/// Text as a report handles it.
pub trait ReportText {
    /// Lower case, each run of digits one `#`, device names without their
    /// number (`/dev/nvme0n1p2` and `/dev/sda2` match), spaces collapsed:
    /// what stays the same from one machine to the next.
    #[must_use]
    fn normalised(&self) -> String;

    /// Eight hex digits naming this failure at `step`: FNV-1a of the
    /// [`normalised`](ReportText::normalised) text, the same in every build.
    #[must_use]
    fn fingerprint_in(&self, step: &str) -> String;

    /// The first line cut to `max` characters, with an ellipsis when it was
    /// longer.
    #[must_use]
    fn first_line_within(&self, max: usize) -> String;

    /// A unit's name with its instance taken out, `app@3.service` as
    /// `app@.service`, so every instance is the same problem.
    #[must_use]
    fn unit_template(&self) -> String;

    /// The text with its first letter in lower case.
    #[must_use]
    fn lower_first(&self) -> String;

    /// Every line quoted with `> `.
    #[must_use]
    fn quoted(&self) -> String;

    /// The text with passwords, keys and cookies, MAC, IP and e-mail
    /// addresses, Tor and I2P names, long runs of hex and each of `private`
    /// (a machine's name, its people) replaced. A report is public; hardware
    /// names, versions and paths stay, since they are what it is for.
    #[must_use]
    fn redacted(&self, private: &[String]) -> String;
}

impl ReportText for str {
    fn normalised(&self) -> String {
        let mut out = String::with_capacity(self.len());
        let lower = self.to_lowercase();
        let mut rest = lower.as_str();
        while let Some(c) = rest.chars().next() {
            if let Some(after) = rest.strip_prefix("/dev/") {
                let end = after
                    .find(|c: char| !c.is_ascii_alphanumeric())
                    .unwrap_or(after.len());
                out.push_str("/dev/#");
                rest = &after[end..];
            } else if c.is_ascii_digit() {
                out.push('#');
                rest = rest.trim_start_matches(|c: char| c.is_ascii_digit());
            } else {
                out.push(c);
                rest = &rest[c.len_utf8()..];
            }
        }
        out.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    fn fingerprint_in(&self, step: &str) -> String {
        let text = format!("{step}\n{}", self.normalised());
        let hash = text.bytes().fold(0x811c_9dc5_u32, |hash, byte| {
            (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193)
        });
        format!("{hash:08x}")
    }

    fn first_line_within(&self, max: usize) -> String {
        let first = self.lines().next().unwrap_or("").trim();
        if first.chars().count() > max {
            format!("{}…", first.chars().take(max).collect::<String>())
        } else {
            first.into()
        }
    }

    fn unit_template(&self) -> String {
        match (self.split_once('@'), self.rsplit_once('.')) {
            (Some((name, _)), Some((_, kind))) => format!("{name}@.{kind}"),
            _ => self.into(),
        }
    }

    fn lower_first(&self) -> String {
        let mut chars = self.chars();
        chars
            .next()
            .map(|c| c.to_lowercase().chain(chars).collect())
            .unwrap_or_default()
    }

    fn quoted(&self) -> String {
        self.lines()
            .map(|l| format!("> {l}"))
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn redacted(&self, private: &[String]) -> String {
        // Secrets first, while the text still looks as it was written.
        let text = Redactor::new(Source::Log).line(self);
        Private::new(private).redact(&text)
    }
}
