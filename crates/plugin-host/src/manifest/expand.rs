//! `${VAR}` and `${VAR:-default}` in a manifest.

use crate::error::{LoadError, LoadResult};

/// Where `${VAR}` is looked up: the daemon's environment, or a map in
/// tests.
pub type Env<'a> = &'a dyn Fn(&str) -> Option<String>;

/// Fills a manifest string in from an [`Env`].
pub struct Expand<'a>(pub Env<'a>);

impl Expand<'_> {
    /// `s` with every `${VAR}` and `${VAR:-default}` filled in. An empty
    /// variable counts as unset.
    ///
    /// # Errors
    /// An unclosed `${`, a bad name, or a `${VAR}` with no default unset.
    pub fn string(&self, s: &str) -> LoadResult<String> {
        let mut out = String::new();
        let mut rest = s;
        while let Some(start) = rest.find("${") {
            out.push_str(&rest[..start]);
            let after = &rest[start + 2..];
            let end = after
                .find('}')
                .ok_or_else(|| LoadError::new(format!("unclosed ${{ in {s:?}")))?;
            let inner = &after[..end];
            let (var, default) = match inner.split_once(":-") {
                Some((v, d)) => (v, Some(d)),
                None => (inner, None),
            };
            if var.is_empty()
                || !var
                    .bytes()
                    .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
            {
                return Err(LoadError::new(format!(
                    "{var:?} in {s:?} is not an environment variable name"
                )));
            }
            match ((self.0)(var).filter(|v| !v.is_empty()), default) {
                (Some(v), _) => out.push_str(&v),
                (None, Some(d)) => out.push_str(d),
                (None, None) => {
                    return Err(LoadError::new(format!(
                        "{s:?} needs ${var}, which the host's environment does not set"
                    )));
                }
            }
            rest = &after[end + 1..];
        }
        out.push_str(rest);
        Ok(out)
    }
}
