//! Where a text came from.

use alloc::vec;
use alloc::vec::Vec;

use crate::Kind;

/// Where the text came from, which decides how forgiving the patterns are.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Source {
    /// OCR's reading of a screen: underscores read as spaces, `@` as a
    /// letter, an unreadable character as `?`. Leans towards hiding.
    Screen,
    /// A line of a journal or a log file: exact, so ordinary lines stay
    /// whole, and a hidden value leaves its label readable.
    Log,
}

impl Source {
    /// Whether the patterns forgive what OCR gets wrong.
    pub(crate) fn forgiving(self) -> bool {
        self == Self::Screen
    }

    /// Whether the label of a hidden value stays: `ghp_[hidden]`.
    pub(crate) fn shows_labels(self) -> bool {
        self == Self::Log
    }

    /// The kinds hidden unless the caller asks for others. A log's are the
    /// credentials; names, numbers and addresses are what a log is for.
    #[must_use]
    pub fn kinds(self) -> Vec<Kind> {
        match self {
            Self::Screen => Kind::all().to_vec(),
            Self::Log => vec![Kind::Password, Kind::Key, Kind::Cookie],
        }
    }
}
