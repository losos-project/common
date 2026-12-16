//! The request a plugin answers.

use crate::wit::types as w;
use crate::{Caller, Form};
use serde::de::DeserializeOwned;
use std::collections::BTreeMap;

/// One request to a route the manifest lists.
#[derive(Debug, Clone)]
pub struct Request {
    pub method: String,
    pub path: String,
    pub route: String,
    pub params: Vec<(String, String)>,
    pub query: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
    pub caller: Caller,
}

impl Request {
    #[doc(hidden)]
    #[must_use]
    pub fn from_wit(r: w::Request) -> Self {
        Request {
            method: r.method,
            path: r.path,
            route: r.route,
            params: r.params,
            query: r.query,
            headers: r.headers,
            body: r.body,
            caller: Caller::from_wit(r.caller),
        }
    }

    #[doc(hidden)]
    #[must_use]
    pub fn into_wit(self) -> w::Request {
        w::Request {
            method: self.method,
            path: self.path,
            route: self.route,
            params: self.params,
            query: self.query,
            headers: self.headers,
            body: self.body,
            caller: self.caller.into_wit(),
        }
    }

    /// A `{name}` segment of the route.
    #[must_use]
    pub fn param(&self, name: &str) -> Option<&str> {
        self.params
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }

    /// A header, by its lower-case name.
    #[must_use]
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }

    /// The query string as a map; the last of a repeated key wins.
    #[must_use]
    pub fn query_map(&self) -> BTreeMap<String, String> {
        self.query
            .split('&')
            .filter(|pair| !pair.is_empty())
            .map(|pair| {
                let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
                (Form::decode(k), Form::decode(v))
            })
            .collect()
    }

    /// One query parameter.
    #[must_use]
    pub fn query_param(&self, name: &str) -> Option<String> {
        self.query_map().remove(name)
    }

    /// The body as JSON, or `None` when it is not.
    #[must_use]
    pub fn json<T: DeserializeOwned>(&self) -> Option<T> {
        serde_json::from_slice(&self.body).ok()
    }

    /// The body as a JSON value; `null` when it is not JSON.
    #[must_use]
    pub fn json_value(&self) -> serde_json::Value {
        serde_json::from_slice(&self.body).unwrap_or_default()
    }
}
