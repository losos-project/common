//! Requests and answers with no web framework: the caller copies its
//! request in and writes the [`Reply`] out with whatever server it runs.

/// What the routes read of a request.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Request {
    query: String,
    headers: Vec<(String, String)>,
}

impl Request {
    /// A request with this query string, without `?`.
    #[must_use]
    pub fn new(query: &str) -> Self {
        Self {
            query: query.to_string(),
            headers: Vec::new(),
        }
    }

    /// This request with one more header.
    #[must_use]
    pub fn with_header(mut self, name: &str, value: &str) -> Self {
        self.headers
            .push((name.to_ascii_lowercase(), value.trim().to_string()));
        self
    }

    /// The query string.
    #[must_use]
    pub fn query(&self) -> &str {
        &self.query
    }

    /// The first header called `name`, trimmed, or `""`.
    #[must_use]
    pub fn header(&self, name: &str) -> &str {
        self.headers
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(name))
            .map_or("", |(_, v)| v.as_str())
    }

    /// Whether the front web server sent it: it sets `X-Losos-Front` on
    /// every request it forwards, and nothing else does.
    #[must_use]
    pub fn forwarded(&self) -> bool {
        self.headers
            .iter()
            .any(|(n, _)| n.eq_ignore_ascii_case("x-losos-front"))
    }
}

/// An answer, for the caller's web server to send.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reply {
    pub status: u16,
    /// `None` leaves the server's default.
    pub content_type: Option<&'static str>,
    /// A download's file name.
    pub attachment: Option<String>,
    /// Send `Cache-Control: no-store` and `X-Content-Type-Options: nosniff`.
    pub no_store: bool,
    pub body: String,
}

impl Reply {
    /// JSON, never stored.
    #[must_use]
    pub fn json(status: u16, value: &serde_json::Value) -> Self {
        Self {
            status,
            content_type: Some("application/json"),
            attachment: None,
            no_store: true,
            body: value.to_string(),
        }
    }

    /// Plain UTF-8 text, never stored.
    #[must_use]
    pub fn text(status: u16, body: String) -> Self {
        Self {
            status,
            content_type: Some("text/plain; charset=utf-8"),
            attachment: None,
            no_store: true,
            body,
        }
    }

    /// A bare refusal in the server's defaults.
    #[must_use]
    pub fn bare(status: u16, body: &str) -> Self {
        Self {
            status,
            content_type: None,
            attachment: None,
            no_store: false,
            body: body.to_string(),
        }
    }
}
