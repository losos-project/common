//! The shapes a manifest's names, paths, programs and endpoints must have.

use crate::error::{LoadError, LoadResult};

/// The checks every manifest entry passes.
pub struct Rules;

impl Rules {
    /// A plugin, lock or timer name: lower-case letters, digits and `-`.
    #[must_use]
    pub fn is_name(s: &str) -> bool {
        !s.is_empty()
            && s.len() <= 48
            && s.bytes().next().is_some_and(|b| b.is_ascii_lowercase())
            && s.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    }

    /// An absolute path with no `.`, `..`, empty segment or trailing `/`.
    #[must_use]
    pub fn is_clean_path(p: &str) -> bool {
        p.starts_with('/')
            && p.len() > 1
            && !p.ends_with('/')
            && !p.contains('\0')
            && p[1..]
                .split('/')
                .all(|seg| !seg.is_empty() && seg != "." && seg != "..")
    }

    /// `/api/a/{b}/c`: literal segments of URL-safe characters and
    /// whole-segment `{name}`s. A pattern may end in one `/`, the index of
    /// a prefix (`/api/basic/`); no other segment may be empty.
    #[must_use]
    pub fn is_route_pattern(p: &str) -> bool {
        let p = p.strip_suffix('/').unwrap_or(p);
        p.len() > 1
            && p[1..].split('/').all(|seg| {
                if let Some(name) = seg.strip_prefix('{').and_then(|s| s.strip_suffix('}')) {
                    !name.is_empty() && name.bytes().all(|b| b.is_ascii_lowercase() || b == b'_')
                } else {
                    !seg.is_empty()
                        && seg != "."
                        && seg != ".."
                        && seg
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
                }
            })
    }

    /// A program that would run anything, so granting it grants root.
    fn runs_anything(base: &str) -> bool {
        matches!(
            base,
            "sh" | "bash"
                | "dash"
                | "zsh"
                | "env"
                | "sudo"
                | "su"
                | "runuser"
                | "setpriv"
                | "nsenter"
                | "systemd-run"
                | "machinectl"
                | "busybox"
                | "xargs"
                | "find"
                | "perl"
                | "python3"
                | "python"
        )
    }

    /// A program is a bare name or a clean absolute path, and never a
    /// shell or another way back to arbitrary commands.
    ///
    /// # Errors
    /// Says which rule `p` breaks.
    pub fn program(p: &str) -> LoadResult<()> {
        let base = p.rsplit('/').next().unwrap_or(p);
        if Rules::runs_anything(base) {
            return Err(LoadError::new(format!(
                "{p:?} would run anything; it cannot be granted"
            )));
        }
        let ok = if p.contains('/') {
            Rules::is_clean_path(p)
        } else {
            !p.is_empty()
                && p.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-_.+".contains(&b))
        };
        if !ok {
            return Err(LoadError::new(format!(
                "{p:?} is not a program name or a clean absolute path"
            )));
        }
        Ok(())
    }

    /// `http://host[:port]`, `https://host[:port]`, `https://*` or
    /// `unix:/path.sock`.
    ///
    /// # Errors
    /// Says which rule `e` breaks.
    pub fn endpoint(e: &str) -> LoadResult<()> {
        if let Some(sock) = e.strip_prefix("unix:") {
            if !Rules::is_clean_path(sock) {
                return Err(LoadError::new(format!(
                    "{e:?}: the socket must be a clean absolute path"
                )));
            }
            return Ok(());
        }
        if e == "https://*" {
            return Ok(());
        }
        let rest = e
            .strip_prefix("http://")
            .or_else(|| e.strip_prefix("https://"))
            .ok_or_else(|| {
                LoadError::new(format!("{e:?} is not an http(s) origin or unix: socket"))
            })?;
        if rest.is_empty()
            || rest.contains('/')
            || rest.contains('@')
            || !rest
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-.:[]".contains(&b))
        {
            return Err(LoadError::new(format!(
                "{e:?} must be an origin: scheme, host and port, nothing more"
            )));
        }
        Ok(())
    }

    /// A unit prefix: `losos-…-`, lower case, digits and `-`.
    #[must_use]
    pub fn is_unit_prefix(p: &str) -> bool {
        p.starts_with("losos-")
            && p.ends_with('-')
            && p.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    }
}
