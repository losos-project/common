//! Which URLs a plugin's endpoints allow.

use crate::wit::Error;

/// A plugin's `http` endpoints.
#[derive(Debug, Clone, Copy)]
pub struct Endpoints<'a>(pub &'a [String]);

/// Where a URL goes, once allowed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    /// What curl is given as the URL.
    pub url: String,
    /// `--unix-socket` for a socket endpoint.
    pub socket: Option<String>,
}

impl Endpoints<'_> {
    /// Whether `rest`, what follows an endpoint in a URL, stays on it.
    fn stays(rest: &str) -> bool {
        rest.is_empty() || rest.starts_with('/') || rest.starts_with('?')
    }

    /// The endpoint `url` is on, as curl needs it.
    fn target(e: &str, url: &str) -> Option<Target> {
        if let Some(sock) = e.strip_prefix("unix:") {
            let rest = url.strip_prefix(e).filter(|r| Endpoints::stays(r))?;
            let path = if rest.is_empty() || rest.starts_with('?') {
                format!("/{rest}")
            } else {
                rest.to_string()
            };
            return Some(Target {
                url: format!("http://localhost{path}"),
                socket: Some(sock.to_string()),
            });
        }
        if e == "https://*" {
            let rest = url.strip_prefix("https://")?;
            let host = rest.split(['/', '?', '#']).next().unwrap_or("");
            return (!host.is_empty() && !host.contains('@')).then(|| Target {
                url: url.to_string(),
                socket: None,
            });
        }
        url.strip_prefix(e)
            .filter(|r| Endpoints::stays(r))
            .map(|_| Target {
                url: url.to_string(),
                socket: None,
            })
    }

    /// Match `url` against the endpoints, or say why not.
    ///
    /// # Errors
    /// [`Error::Denied`] for a URL on none of them.
    pub fn allow(&self, url: &str) -> Result<Target, Error> {
        if url.contains(|c: char| c.is_whitespace() || c.is_control()) {
            return Err(Error::Denied(
                "the URL has a space or a control character".to_string(),
            ));
        }
        self.0
            .iter()
            .find_map(|e| Endpoints::target(e, url))
            .ok_or_else(|| {
                Error::Denied(format!(
                    "{} is not one of the manifest's http endpoints",
                    url.split('?').next().unwrap_or(url)
                ))
            })
    }
}
