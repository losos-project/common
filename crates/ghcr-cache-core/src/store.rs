//! What is said to a key-value store such as Valkey or Redis, which keeps
//! the totals while the proxy is stopped.

use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};
use core::fmt::{self, Debug, Formatter};

/// Where the store is: `redis://host:port`, with `:password@` before the
/// host when it wants one.
#[derive(Clone, PartialEq, Eq)]
pub struct StoreAddress {
    host: String,
    password: Option<String>,
}

/// The password stays out of every log.
impl Debug for StoreAddress {
    fn fmt(&self, text: &mut Formatter<'_>) -> fmt::Result {
        write!(text, "StoreAddress({})", self.host)
    }
}

impl StoreAddress {
    /// None for text that is no such address.
    #[must_use]
    pub fn parse(address: &str) -> Option<StoreAddress> {
        let rest = address.strip_prefix("redis://")?;
        let rest = rest.split('/').next()?;
        let (login, host) = rest.rsplit_once('@').unwrap_or(("", rest));
        let password = login.split_once(':').map(|(_user, password)| password);
        let (name, port) = host.rsplit_once(':').unwrap_or((host, "6379"));
        port.parse::<u16>().ok().filter(|_port| !name.is_empty())?;
        Some(StoreAddress {
            host: format!("{name}:{port}"),
            password: password
                .filter(|text| !text.is_empty())
                .map(ToString::to_string),
        })
    }

    /// The host and port to connect to.
    #[must_use]
    pub fn host(&self) -> &str {
        &self.host
    }

    #[must_use]
    pub fn password(&self) -> Option<&str> {
        self.password.as_deref()
    }
}

/// A Postgres address, kept as it was given. The password stays out of
/// every log.
#[derive(Clone, PartialEq, Eq)]
pub struct PostgresAddress(String);

impl PostgresAddress {
    /// None for empty text.
    #[must_use]
    pub fn new(address: String) -> Option<PostgresAddress> {
        (!address.is_empty()).then_some(PostgresAddress(address))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Debug for PostgresAddress {
    fn fmt(&self, text: &mut Formatter<'_>) -> fmt::Result {
        text.write_str("PostgresAddress")
    }
}

/// One answer of the store.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reply {
    Text(String),
    Number(u64),
    Nothing,
    Refused(String),
}

impl Reply {
    /// The bytes of one command, each word with its length.
    #[must_use]
    pub fn command(words: &[&str]) -> Vec<u8> {
        let mut bytes = format!("*{}\r\n", words.len());
        for word in words {
            bytes.extend(["$", &word.len().to_string(), "\r\n", word, "\r\n"]);
        }
        bytes.into_bytes()
    }

    /// The first answer in `bytes` and how many bytes it took, or None
    /// while its end has not come.
    #[must_use]
    pub fn read(bytes: &[u8]) -> Option<(Reply, usize)> {
        let end = bytes.windows(2).position(|pair| pair == b"\r\n")?;
        let line = String::from_utf8_lossy(bytes.get(1..end)?).to_string();
        let start = end + 2;
        let reply = match bytes[0] {
            b'+' => Reply::Text(line),
            b':' => line
                .parse()
                .map_or_else(|_error| Reply::Refused(line.clone()), Reply::Number),
            b'$' => {
                let Ok(length) = line.parse::<usize>() else {
                    return Some((Reply::Nothing, start));
                };
                let text = bytes.get(start..start + length)?;
                bytes.get(start + length..start + length + 2)?;
                let text = String::from_utf8_lossy(text).to_string();
                return Some((Reply::Text(text), start + length + 2));
            }
            _ => Reply::Refused(line),
        };
        Some((reply, start))
    }
}
