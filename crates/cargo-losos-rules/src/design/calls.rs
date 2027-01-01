//! The last words of the function a call names.

use std::fmt;

/// A called path, such as `gpui::rgb`.
pub(crate) struct Called<'a>(Option<&'a syn::Path>);

impl<'a> Called<'a> {
    /// What `func`, the function part of a call, names.
    pub(crate) fn new(func: &'a syn::Expr) -> Called<'a> {
        Called(match func {
            syn::Expr::Path(path) => Some(&path.path),
            _ => None,
        })
    }

    pub(crate) fn of(path: &'a syn::Path) -> Called<'a> {
        Called(Some(path))
    }

    /// Whether the last segment is one of `names`.
    pub(crate) fn is(&self, names: &[&str]) -> bool {
        self.0
            .and_then(|path| path.segments.last())
            .is_some_and(|last| names.iter().any(|name| last.ident == name))
    }

    /// Whether the path ends in `owner::name`.
    pub(crate) fn is_of(&self, owner: &str, name: &str) -> bool {
        let Some(path) = self.0 else {
            return false;
        };
        let mut last = path.segments.iter().rev().map(|segment| &segment.ident);
        last.next().is_some_and(|ident| ident == name)
            && last.next().is_some_and(|ident| ident == owner)
    }
}

impl fmt::Display for Called<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let last = self.0.and_then(|path| path.segments.last());
        last.map_or(Ok(()), |last| write!(f, "{}", last.ident))
    }
}
