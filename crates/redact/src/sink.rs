//! Where the rules put what they find.

use alloc::vec::Vec;
use core::ops::Range;

use crate::{Found, Kind};

/// The spans found so far, of the kinds the caller asked for.
pub(crate) struct Sink<'a> {
    kinds: &'a [Kind],
    found: Vec<Found>,
}

impl<'a> Sink<'a> {
    pub(crate) fn new(kinds: &'a [Kind]) -> Self {
        Self {
            kinds,
            found: Vec::new(),
        }
    }

    /// Keeps `range` if it is not empty and `kind` is one asked for.
    pub(crate) fn push(&mut self, range: Range<usize>, kind: Kind) {
        if self.kinds.contains(&kind) {
            self.force(range, kind);
        }
    }

    /// Keeps `range` whatever its kind, if it is not empty.
    pub(crate) fn force(&mut self, range: Range<usize>, kind: Kind) {
        if !range.is_empty() {
            self.found.push(Found { range, kind });
        }
    }

    /// Whether something found already covers part of `range`.
    pub(crate) fn claimed(&self, range: &Range<usize>) -> bool {
        self.found
            .iter()
            .any(|f| f.range.start < range.end && range.start < f.range.end)
    }

    pub(crate) fn finish(self) -> Vec<Found> {
        Found::merge(self.found)
    }
}
