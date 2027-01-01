//! A secret found in a text.

use alloc::vec::Vec;
use core::ops::Range;

use crate::Kind;

/// A secret found in a text: its bytes and its kind.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Found {
    /// Byte range in the text.
    pub range: Range<usize>,
    /// What it is.
    pub kind: Kind,
}

impl Found {
    /// Sorts `found` and merges overlapping ranges, keeping the kind of the
    /// one that starts first.
    pub(crate) fn merge(mut found: Vec<Self>) -> Vec<Self> {
        found.sort_by_key(|f| (f.range.start, core::cmp::Reverse(f.range.end)));
        let mut merged: Vec<Self> = Vec::with_capacity(found.len());
        for f in found {
            match merged.last_mut() {
                Some(last) if f.range.start < last.range.end => {
                    last.range.end = last.range.end.max(f.range.end);
                }
                _ => merged.push(f),
            }
        }
        merged
    }
}
