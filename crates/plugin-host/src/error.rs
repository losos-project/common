//! Why the plugins did not load.

use std::fmt;

/// A plugin that cannot be trusted, read, parsed or compiled. The host
/// refuses to start on one rather than run with part of its routes gone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadError(String);

impl LoadError {
    #[must_use]
    pub fn new(why: impl Into<String>) -> Self {
        LoadError(why.into())
    }

    /// The same error, with what was being done when it happened.
    #[must_use]
    pub fn within(self, what: &str) -> Self {
        LoadError(format!("{what}: {}", self.0))
    }
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for LoadError {}

/// What loading returns.
pub type LoadResult<T> = Result<T, LoadError>;
