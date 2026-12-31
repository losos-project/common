//! The known paths as one text, for a store that proxies read at their start.

use alloc::{
    string::{String, ToString},
    vec::Vec,
};
use core::borrow::Borrow;

use crate::artifact::Artifact;

/// Each path has a line with its hash and where its NAR lies, then its
/// narinfo, then an empty line.
pub struct SharedList;

impl SharedList {
    /// The store may be shared, so the text takes at most `limit` bytes:
    /// paths that no longer fit are left out.
    pub fn text<Hash: AsRef<str>, Held: Borrow<Artifact>>(
        paths: impl IntoIterator<Item = (Hash, Held)>,
        limit: usize,
    ) -> String {
        let mut text = String::new();
        for (hash, held) in paths {
            let held = held.borrow();
            let size = held.nar_size().to_string();
            let entry = [
                hash.as_ref(),
                " ",
                held.nar_digest(),
                " ",
                &size,
                "\n",
                held.narinfo().trim_end(),
                "\n\n",
            ];
            let length: usize = entry.iter().map(|part| part.len()).sum();
            if text.len() + length > limit {
                break;
            }
            text.extend(entry);
        }
        text
    }

    /// The paths in `text`, without those that make no sense.
    #[must_use]
    pub fn read(text: &str) -> Vec<(&str, Artifact)> {
        text.split("\n\n").filter_map(Self::entry).collect()
    }

    fn entry(entry: &str) -> Option<(&str, Artifact)> {
        let (first, narinfo) = entry.split_once('\n')?;
        let mut words = first.split(' ');
        let (hash, digest, size) = (words.next()?, words.next()?, words.next()?);
        let narinfo = [narinfo, "\n"].concat();
        let held = Artifact::from_list(narinfo, digest.to_string(), size.parse().ok()?)?;
        Some((hash, held))
    }
}
