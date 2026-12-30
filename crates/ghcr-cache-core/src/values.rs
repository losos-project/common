//! Name/value pairs, read as text or numbers with a fallback.

use alloc::{
    collections::BTreeMap,
    string::{String, ToString},
};
use core::str::FromStr;

pub(crate) struct Values(BTreeMap<String, String>);

impl Values {
    pub(crate) fn new(pairs: impl IntoIterator<Item = (String, String)>) -> Values {
        Values(pairs.into_iter().collect())
    }

    /// An empty value counts as none.
    pub(crate) fn text(&self, key: &str, fallback: &str) -> String {
        self.0
            .get(key)
            .filter(|value| !value.is_empty())
            .cloned()
            .unwrap_or_else(|| fallback.to_string())
    }

    pub(crate) fn number<Value: FromStr>(&self, key: &str, fallback: Value) -> Value {
        self.0
            .get(key)
            .and_then(|value| value.parse::<Value>().ok())
            .unwrap_or(fallback)
    }
}
