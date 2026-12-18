//! The elements a document may use: `LosOS`'s components and a few plain
//! HTML ones. Anything else is refused. A component is markup, never code:
//! its props are strings checked here, and the HTML each one becomes is
//! written by the writer (`render/`), not by the document.

/// One element a document may write: a component, or a plain HTML element
/// written as itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Element {
    Callout,
    Details,
    Columns,
    Column,
    Tabs,
    Tab,
    Figure,
    Embed,
    Button,
    Slide,
    Notes,
    PageBreak,
    TableOfContents,
    ListOfFigures,
    Ref,
    Header,
    LetterPart,
    Footer,
    PageNumber,
    Table,
    Row,
    Cell,
    Comment,
    Equation,
    Chart,
    Mention,
    Date,
    Issue,
    Board,
    Abbr,
    Br,
    Kbd,
    Mark,
    Strike,
    Small,
    Sub,
    Sup,
    Underline,
}

impl Element {
    /// Every element, the components first, in README.md's order.
    #[must_use]
    pub fn all() -> &'static [Element] {
        use Element::{
            Abbr, Board, Br, Button, Callout, Cell, Chart, Column, Columns, Comment, Date, Details,
            Embed, Equation, Figure, Footer, Header, Issue, Kbd, LetterPart, ListOfFigures, Mark,
            Mention, Notes, PageBreak, PageNumber, Ref, Row, Slide, Small, Strike, Sub, Sup, Tab,
            Table, TableOfContents, Tabs, Underline,
        };
        &[
            Callout,
            Details,
            Columns,
            Column,
            Tabs,
            Tab,
            Figure,
            Embed,
            Button,
            Slide,
            Notes,
            PageBreak,
            TableOfContents,
            ListOfFigures,
            Ref,
            Header,
            LetterPart,
            Footer,
            PageNumber,
            Table,
            Row,
            Cell,
            Comment,
            Equation,
            Chart,
            Mention,
            Date,
            Issue,
            Board,
            Abbr,
            Br,
            Kbd,
            Mark,
            Strike,
            Small,
            Sub,
            Sup,
            Underline,
        ]
    }

    /// The element a JSX name stands for, if a document may use it.
    #[must_use]
    pub fn find(name: &str) -> Option<Element> {
        Self::all().iter().copied().find(|e| e.name() == name)
    }

    /// Whether it is a plain HTML element rather than a component.
    #[must_use]
    pub fn is_intrinsic(self) -> bool {
        self.name().starts_with(|c: char| c.is_ascii_lowercase())
    }

    /// Whether it sits inside a line of text, rather than being a block.
    #[must_use]
    pub fn is_inline(self) -> bool {
        self.is_intrinsic()
            || matches!(
                self,
                Element::Button
                    | Element::Comment
                    | Element::Date
                    | Element::Embed
                    | Element::Equation
                    | Element::Issue
                    | Element::Mention
                    | Element::PageNumber
                    | Element::Ref
            )
    }

    /// The name a document writes.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Element::Callout => "Callout",
            Element::Details => "Details",
            Element::Columns => "Columns",
            Element::Column => "Column",
            Element::Tabs => "Tabs",
            Element::Tab => "Tab",
            Element::Figure => "Figure",
            Element::Embed => "Embed",
            Element::Button => "Button",
            Element::Slide => "Slide",
            Element::Notes => "Notes",
            Element::PageBreak => "PageBreak",
            Element::TableOfContents => "TableOfContents",
            Element::ListOfFigures => "ListOfFigures",
            Element::Ref => "Ref",
            Element::Header => "Header",
            Element::LetterPart => "LetterPart",
            Element::Footer => "Footer",
            Element::PageNumber => "PageNumber",
            Element::Table => "Table",
            Element::Row => "Row",
            Element::Cell => "Cell",
            Element::Comment => "Comment",
            Element::Equation => "Equation",
            Element::Chart => "Chart",
            Element::Mention => "Mention",
            Element::Date => "Date",
            Element::Issue => "Issue",
            Element::Board => "Board",
            Element::Abbr => "abbr",
            Element::Br => "br",
            Element::Kbd => "kbd",
            Element::Mark => "mark",
            Element::Strike => "s",
            Element::Small => "small",
            Element::Sub => "sub",
            Element::Sup => "sup",
            Element::Underline => "u",
        }
    }
}
