//! The last word on what reaches a page: an allowlist of tags, attributes,
//! classes and URL schemes, applied to everything the writer wrote, raw
//! HTML from a `.md` file and a Notes pass's output included.
//!
//! What it keeps out: scripts, styles, frames, forms and their fields,
//! event handlers, `style` attributes (an admin page's CSP refuses them,
//! and they could dress a document up as the page around it), any URL
//! scheme but http, https and mailto, and any class but the document's own
//! classes, so a note cannot borrow the page's layout classes.

mod allow;
mod svg;

use allow::Allowed;
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;
use svg::Svg;

/// Which allowlist runs.
#[derive(Clone, Copy)]
pub(crate) enum Allowlist {
    /// A document's.
    Document,
    /// A page's: the document's, and the placeholder a page's blocks become
    /// (`crate::page`), which only that module writes.
    Page,
}

impl Allowlist {
    /// HTML with everything outside the allowlist taken out.
    pub(crate) fn clean(self, html: &str) -> String {
        self.builder().clean(html).to_string()
    }

    fn builder(self) -> &'static ammonia::Builder<'static> {
        static DOCUMENT: OnceLock<ammonia::Builder<'static>> = OnceLock::new();
        static PAGE: OnceLock<ammonia::Builder<'static>> = OnceLock::new();
        match self {
            Allowlist::Document => DOCUMENT.get_or_init(|| Self::make(&[])),
            Allowlist::Page => PAGE.get_or_init(|| Self::make(&[crate::page::Placeholder::tag()])),
        }
    }

    fn make(extra: &[&'static str]) -> ammonia::Builder<'static> {
        let mut b = ammonia::Builder::empty();
        let svg = Svg::tags();
        b.tags(
            Allowed::tags()
                .iter()
                .chain(extra)
                .chain(&svg)
                .copied()
                .collect::<HashSet<_>>(),
        )
        .tag_attributes(Self::tag_attributes())
        .generic_attributes(["class", "id"].into_iter().collect())
        .generic_attribute_prefixes(["data-"].into_iter().collect())
        .url_schemes(["http", "https", "mailto"].into_iter().collect())
        .url_relative(ammonia::UrlRelative::PassThrough)
        .link_rel(Some("noopener noreferrer"))
        .strip_comments(true)
        .attribute_filter(|element, attribute, value| {
            Self::filter(element, attribute, value).map(Into::into)
        });
        b
    }

    fn tag_attributes() -> HashMap<&'static str, HashSet<&'static str>> {
        let mut map = Allowed::tag_attributes()
            .iter()
            .map(|(t, a)| (*t, a.iter().copied().collect::<HashSet<_>>()))
            .collect::<HashMap<_, _>>();
        for tag in Allowed::tags().iter().filter(|t| Allowed::is_math(t)) {
            map.entry(*tag)
                .or_default()
                .extend(Allowed::math_attributes().iter().copied());
        }
        for tag in Svg::tags() {
            map.entry(tag).or_default().extend(Svg::attributes(tag));
        }
        map
    }

    /// The value an attribute keeps, if it keeps one.
    fn filter(element: &str, attribute: &str, value: &str) -> Option<String> {
        match attribute {
            "encoding" => (value == "application/x-tex").then(|| value.into()),
            a if Allowed::is_math(element) && Allowed::math_attributes().contains(&a) => {
                Allowed::math_value_ok(value).then(|| value.into())
            }
            "class" => {
                let kept: Vec<&str> = value
                    .split_whitespace()
                    .filter(|t| Allowed::class_ok(t))
                    .collect();
                (!kept.is_empty()).then(|| kept.join(" "))
            }
            "id" => Allowed::id_ok(value).then(|| value.into()),
            "align" => matches!(value, "left" | "center" | "right").then(|| value.into()),
            "colspan" | "rowspan" | "start" => (value.len() <= 6
                && value.bytes().all(|b| b.is_ascii_digit()))
            .then(|| value.into()),
            a if a.starts_with("data-") => {
                let name_ok =
                    a.len() <= 40 && a[5..].bytes().all(|b| b.is_ascii_lowercase() || b == b'-');
                (name_ok && value.len() <= 4096).then(|| value.into())
            }
            a if Svg::has(element) => Svg::value(a, value),
            _ => Some(value.into()),
        }
    }
}
