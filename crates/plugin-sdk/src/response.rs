//! What a plugin answers.

use crate::wit::types as w;
use crate::{Config, Log};

/// One answer: a status, headers and a body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl Response {
    #[must_use]
    pub fn new(status: u16) -> Self {
        Response {
            status,
            headers: Vec::new(),
            body: Vec::new(),
        }
    }

    /// A JSON body.
    #[must_use]
    pub fn json(status: u16, value: &serde_json::Value) -> Self {
        Response::new(status)
            .header("content-type", "application/json")
            .body(serde_json::to_vec(value).unwrap_or_default())
    }

    /// 200 with a JSON body.
    #[must_use]
    pub fn ok(value: &serde_json::Value) -> Self {
        Response::json(200, value)
    }

    /// `{"error": message}`, the shape every admin page reads.
    #[must_use]
    pub fn error(status: u16, message: &str) -> Self {
        Response::json(status, &serde_json::json!({ "error": message }))
    }

    /// The 500 for a failure whose detail is for the journal only: the
    /// detail is logged here, and the client is sent to the host's journal
    /// by the name the host gives ([`Config::host_name`]).
    #[must_use]
    pub fn failed(detail: &dyn std::fmt::Display) -> Self {
        Log::error(&format!("command failed: {detail:#}"));
        let host = Config::host_name();
        Response::error(500, &format!("command failed; see the {host} journal"))
    }

    /// Bytes of a given type.
    #[must_use]
    pub fn bytes(status: u16, content_type: &str, body: Vec<u8>) -> Self {
        Response::new(status)
            .header("content-type", content_type)
            .body(body)
    }

    #[must_use]
    pub fn header(mut self, name: &str, value: &str) -> Self {
        self.headers
            .push((name.to_ascii_lowercase(), value.to_string()));
        self
    }

    #[must_use]
    pub fn body(mut self, body: Vec<u8>) -> Self {
        self.body = body;
        self
    }

    #[doc(hidden)]
    #[must_use]
    pub fn into_wit(self) -> w::Response {
        w::Response {
            status: self.status,
            headers: self.headers,
            body: self.body,
        }
    }

    #[doc(hidden)]
    #[must_use]
    pub fn from_wit(r: w::Response) -> Self {
        Response {
            status: r.status,
            headers: r.headers,
            body: r.body,
        }
    }

    /// The body as JSON, for tests and for [`crate::Dispatch`].
    #[must_use]
    pub fn json_value(&self) -> serde_json::Value {
        serde_json::from_slice(&self.body).unwrap_or_default()
    }
}
