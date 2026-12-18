//! Each element's props: what they may hold, and which it cannot do
//! without.

use crate::{Element, Prop};

impl Element {
    /// The props it takes, by name.
    #[must_use]
    pub fn props(self) -> &'static [(&'static str, Prop)] {
        match self {
            Element::Callout => &[
                (
                    "type",
                    Prop::Choice(&["note", "tip", "important", "warning", "caution"]),
                ),
                ("title", Prop::Text),
            ],
            Element::Details => &[("summary", Prop::Text), ("open", Prop::Flag)],
            Element::Tab => &[("label", Prop::Text)],
            Element::Figure => &[
                ("src", Prop::File),
                ("alt", Prop::Text),
                ("caption", Prop::Text),
                ("id", Prop::Text),
                ("kind", Prop::Choice(&["figure", "table", "listing"])),
            ],
            Element::Embed => &[("href", Prop::Url), ("title", Prop::Text)],
            Element::Button => &[
                ("href", Prop::Url),
                (
                    "variant",
                    Prop::Choice(&["primary", "secondary", "outline", "ghost", "link"]),
                ),
                ("size", Prop::Choice(&["sm", "md", "lg"])),
            ],
            Element::Slide => &[(
                "layout",
                Prop::Choice(&["title", "content", "two-columns", "picture"]),
            )],
            Element::ListOfFigures => &[
                ("kind", Prop::Choice(&["figure", "table", "listing"])),
                ("title", Prop::Text),
            ],
            Element::Ref => &[("to", Prop::Text)],
            Element::LetterPart => &[(
                "part",
                Prop::Choice(&[
                    "return",
                    "address",
                    "info",
                    "reference",
                    "date",
                    "head",
                    "signature",
                ]),
            )],
            Element::Table => &[("caption", Prop::Text), ("id", Prop::Text)],
            Element::Row => &[("header", Prop::Flag)],
            Element::Cell => &[
                ("colSpan", Prop::Number),
                ("rowSpan", Prop::Number),
                ("align", Prop::Choice(&["left", "center", "right"])),
            ],
            Element::Comment => &[
                ("id", Prop::Text),
                ("author", Prop::Text),
                ("date", Prop::Date),
                ("text", Prop::Text),
            ],
            Element::Equation => &[("tex", Prop::Text), ("inline", Prop::Flag)],
            Element::Chart => &[
                ("src", Prop::File),
                ("range", Prop::Text),
                ("data", Prop::Text),
                ("series", Prop::Text),
                (
                    "type",
                    Prop::Choice(&["bar", "line", "area", "pie", "donut"]),
                ),
                ("title", Prop::Text),
                ("id", Prop::Text),
            ],
            Element::Mention => &[("login", Prop::Text)],
            Element::Date => &[
                ("value", Prop::Date),
                ("format", Prop::Choice(&["short", "long"])),
            ],
            Element::Issue => &[("id", Prop::Text)],
            Element::Board => &[
                ("project", Prop::Text),
                ("state", Prop::Text),
                ("assignee", Prop::Text),
                ("label", Prop::Text),
                ("q", Prop::Text),
                ("layout", Prop::Choice(&["list", "board"])),
                ("title", Prop::Text),
                ("limit", Prop::Number),
            ],
            Element::TableOfContents | Element::Abbr => &[("title", Prop::Text)],
            _ => &[],
        }
    }

    /// Props without which the element is drawn as its children alone.
    #[must_use]
    pub fn required(self) -> &'static [&'static str] {
        match self {
            Element::Tab => &["label"],
            Element::Embed | Element::Button => &["href"],
            Element::Ref => &["to"],
            Element::Issue => &["id"],
            Element::LetterPart => &["part"],
            Element::Comment => &["text"],
            Element::Equation => &["tex"],
            Element::Mention => &["login"],
            Element::Date => &["value"],
            _ => &[],
        }
    }

    /// What its prop `name` may hold, if it has one.
    #[must_use]
    pub fn prop(self, name: &str) -> Option<Prop> {
        self.props()
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, p)| *p)
    }
}
