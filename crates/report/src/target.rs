//! Where reports go and how to sign in to send them.

use alloc::borrow::ToOwned;
use alloc::string::String;

/// A repository to file issues in and the GitHub App to sign in with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    /// `owner/name`.
    pub repo: String,
    /// The GitHub App's client ID, which the device flow names it by. Not
    /// a secret: GitHub shows it on the sign-in page. Each system's image
    /// supplies its own.
    pub client_id: String,
    /// Where GitHub signs people in, `https://github.com`.
    pub login: String,
    /// GitHub's REST API, `https://api.github.com`.
    pub api: String,
}

impl Target {
    /// From the four settings, when the first two say where to send. The
    /// last two default to GitHub's own and point at a stand-in in tests.
    #[must_use]
    pub fn from_settings(
        repo: Option<&str>,
        client_id: Option<&str>,
        login: Option<&str>,
        api: Option<&str>,
    ) -> Option<Self> {
        let set = |v: Option<&str>| {
            v.map(str::trim)
                .filter(|v| !v.is_empty())
                .map(str::to_owned)
        };
        Some(Self {
            repo: set(repo).filter(|r| Self::is_repo(r))?,
            client_id: set(client_id)?,
            login: set(login).unwrap_or_else(|| "https://github.com".to_owned()),
            api: set(api).unwrap_or_else(|| "https://api.github.com".to_owned()),
        })
    }

    /// `owner/name` with GitHub's characters only.
    #[must_use]
    pub fn is_repo(repo: &str) -> bool {
        let ok = |part: &str| {
            !part.is_empty()
                && part.len() <= 100
                && part
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
        };
        repo.split_once('/')
            .is_some_and(|(owner, name)| ok(owner) && ok(name))
    }
}
