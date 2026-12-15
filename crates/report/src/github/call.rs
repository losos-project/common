//! The requests a report makes to GitHub, and how a caller makes them.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write;

use serde_json::Value;

/// One request to GitHub.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Call {
    /// A form posted to the sign-in endpoints, which answer JSON when the
    /// request accepts `application/json`.
    Form {
        url: String,
        fields: Vec<(String, String)>,
    },
    /// A `GET` of the API with these query fields, with the token.
    Get {
        url: String,
        query: Vec<(String, String)>,
        token: String,
    },
    /// A JSON body posted to the API, with the token.
    Post {
        url: String,
        body: Value,
        token: String,
    },
}

/// How a caller reaches GitHub and waits between polls: a host import in a
/// WebAssembly plugin, curl on a machine, a script of answers in tests.
pub trait Transport {
    /// The status and the JSON that came back (`Value::Null` when it was
    /// not JSON).
    ///
    /// # Errors
    /// Why GitHub could not be reached, as a sentence for the person.
    fn call(&mut self, call: &Call) -> Result<(u16, Value), String>;

    /// Wait `secs` seconds before the next poll. `false` when the person
    /// cancelled meanwhile.
    fn wait(&mut self, secs: u64) -> bool;
}

/// What sending tells the person as it goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Progress {
    /// Open `uri` and enter `code` there, within `expires` seconds.
    SignIn {
        uri: String,
        code: String,
        expires: u64,
    },
    /// Filed at `url`; `existing` when it went onto an issue already open.
    Sent { url: String, existing: bool },
}

/// Form and query fields as a caller sends them.
pub trait FormFields {
    /// `a=1&b=2`, escaped for a form body or a query string.
    #[must_use]
    fn form_encoded(&self) -> String;
}

impl FormFields for [(String, String)] {
    fn form_encoded(&self) -> String {
        let escaped = |text: &str| {
            text.bytes()
                .fold(String::with_capacity(text.len()), |mut out, b| {
                    if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
                        out.push(char::from(b));
                    } else {
                        let _ = write!(out, "%{b:02X}");
                    }
                    out
                })
        };
        self.iter()
            .map(|(k, v)| format!("{}={}", escaped(k), escaped(v)))
            .collect::<Vec<_>>()
            .join("&")
    }
}
