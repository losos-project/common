//! The bounds a document and its equations are held to.

/// Each bound, as a number through [`Limit::get`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Limit {
    /// The largest document read, in bytes (about 500 pages). markdown-rs
    /// takes time that grows faster than the document, so a bigger one is
    /// an error the page can show as plain text instead.
    Source = 1_048_576,
    /// How deep quotes, lists and elements may nest: markdown-rs recurses,
    /// and past a few thousand levels it overflows a 1 MiB stack.
    Nesting = 100,
    /// How deep the writer draws elements before the rest is text: the
    /// tree is checked at [`Limit::Nesting`], this holds for what a pass adds.
    Depth = 128,
    /// The longest equation converted. A longer one stays `TeX`, as text.
    Tex = 4096,
    /// How deep braces and environments may nest in one equation:
    /// math-core recurses as it parses, and nobody writes twenty.
    TexNesting = 32,
}

impl Limit {
    /// The bound as a number.
    #[must_use]
    pub const fn get(self) -> usize {
        self as usize
    }
}
