//! The tables the allowlist is built from, and its checks on a value.

/// What the allowlist keeps.
pub(super) enum Allowed {}

impl Allowed {
    /// The HTML and `MathML` elements. ammonia keeps each element in the
    /// namespace it belongs to, so no `MathML` one can carry HTML out of it.
    pub(super) fn tags() -> &'static [&'static str] {
        &[
            "a",
            "abbr",
            "aside",
            "blockquote",
            "br",
            "caption",
            "code",
            "del",
            "details",
            "div",
            "em",
            "figcaption",
            "figure",
            "footer",
            "h1",
            "h2",
            "h3",
            "h4",
            "h5",
            "h6",
            "header",
            "hr",
            "img",
            "kbd",
            "li",
            "mark",
            "nav",
            "ol",
            "p",
            "pre",
            "s",
            "section",
            "small",
            "span",
            "strong",
            "sub",
            "summary",
            "sup",
            "table",
            "tbody",
            "td",
            "th",
            "thead",
            "time",
            "tr",
            "u",
            "ul", // MathML Core, as the equation writer writes it.
            "annotation",
            "math",
            "menclose",
            "merror",
            "mfrac",
            "mi",
            "mmultiscripts",
            "mn",
            "mo",
            "mover",
            "mpadded",
            "mphantom",
            "mprescripts",
            "mroot",
            "mrow",
            "ms",
            "mspace",
            "msqrt",
            "mstyle",
            "msub",
            "msubsup",
            "msup",
            "mtable",
            "mtd",
            "mtext",
            "mtr",
            "munder",
            "munderover",
            "semantics",
        ]
    }

    /// `MathML`'s layout attributes: words, numbers and lengths, nothing that
    /// names a URL or a script.
    pub(super) fn math_attributes() -> &'static [&'static str] {
        &[
            "accent",
            "accentunder",
            "columnspan",
            "depth",
            "display",
            "displaystyle",
            "fence",
            "form",
            "height",
            "largeop",
            "linethickness",
            "lspace",
            "mathvariant",
            "maxsize",
            "minsize",
            "movablelimits",
            "rowspan",
            "rspace",
            "scriptlevel",
            "separator",
            "stretchy",
            "symmetric",
            "voffset",
            "width",
        ]
    }

    /// The attributes particular elements may carry.
    pub(super) fn tag_attributes() -> &'static [(&'static str, &'static [&'static str])] {
        &[
            ("a", &["href", "title"]),
            ("abbr", &["title"]),
            ("details", &["open"]),
            ("img", &["src", "alt", "title"]),
            ("ol", &["start"]),
            ("td", &["align", "colspan", "rowspan"]),
            ("th", &["align", "colspan", "rowspan"]),
            ("time", &["datetime"]),
            ("annotation", &["encoding"]),
        ]
    }

    /// Class names that may stay: exact, or a prefix ending in `-`. The
    /// last five are Notes' own syntax (its pass in this crate).
    fn classes() -> &'static [&'static str] {
        &[
            "callout",
            "callout-",
            "contains-task-list",
            "footnote-",
            "footnotes",
            "language-",
            "math-",
            "mdx-",
            "menclose-",
            "page-break",
            "letter-",
            "task-box",
            "task-list-item",
            "losos-",
            "is-",
            "wikilink",
            "tag",
            "note-embed",
            "embed-",
        ]
    }

    pub(super) fn math_value_ok(value: &str) -> bool {
        value.len() <= 32
            && value
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'+' | b'%' | b' '))
    }

    pub(super) fn class_ok(token: &str) -> bool {
        !token.is_empty()
            && token.len() <= 64
            && token.bytes().all(|b| {
                b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b'+' || b == b'#'
            })
            && Self::classes().iter().any(|c| {
                if c.ends_with('-') {
                    token.starts_with(c)
                } else {
                    token == *c
                }
            })
    }

    /// An id a heading, footnote or Notes block may carry: short and plain,
    /// so it cannot stand in for a property of the page.
    pub(super) fn id_ok(id: &str) -> bool {
        !id.is_empty()
            && id.len() <= 128
            && !id.contains(|c: char| c.is_whitespace() || c == '"' || c == '<' || c == '>')
    }

    pub(super) fn is_math(tag: &str) -> bool {
        matches!(tag, "math" | "semantics" | "annotation")
            || (tag.starts_with('m') && tag != "mark")
    }
}
