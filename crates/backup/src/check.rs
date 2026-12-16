//! Each field of a bucket's settings, and what is wrong with one.

use std::fmt;
use std::net::{Ipv4Addr, Ipv6Addr};

/// A field a person types. Nothing a field accepts can break the
/// credential file: no quotes, backslashes, whitespace or `$`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    /// `https://host[:port]`, no path; `http://` only for [`Field::lan_host`].
    Endpoint = 200,
    /// 3 to 63 lowercase letters, digits, dots and hyphens.
    Bucket = 63,
    /// A folder inside the bucket.
    Prefix = 100,
    /// Lowercase letters, digits and hyphens.
    Region = 40,
    /// An access key id or a secret. AWS uses 20 and 40 characters.
    Key = 128,
}

impl Field {
    /// The longest value accepted.
    #[must_use]
    pub fn max(self) -> usize {
        self as usize
    }

    /// Whether `value` is acceptable for this field.
    #[must_use]
    pub fn accepts(self, value: &str) -> bool {
        let v = value.as_bytes();
        if v.len() > self.max() {
            return false;
        }
        match self {
            Field::Endpoint => Field::endpoint(value),
            Field::Bucket => {
                v.len() >= 3
                    && v.iter().all(|c| {
                        c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, b'.' | b'-')
                    })
                    && v[0].is_ascii_alphanumeric()
            }
            Field::Prefix => {
                !value.contains("//")
                    && !value.split('/').any(|seg| seg == "." || seg == "..")
                    && v.iter().all(|c| {
                        c.is_ascii_alphanumeric() || matches!(c, b'.' | b'-' | b'_' | b'/')
                    })
            }
            Field::Region => v
                .iter()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'-'),
            Field::Key => {
                !v.is_empty()
                    && v.iter().all(|c| {
                        c.is_ascii_alphanumeric()
                            || matches!(c, b'/' | b'+' | b'=' | b'.' | b'_' | b'-')
                    })
            }
        }
    }

    /// An endpoint: https anywhere, plain http only on the person's network.
    fn endpoint(url: &str) -> bool {
        let (rest, plain) = match (url.strip_prefix("https://"), url.strip_prefix("http://")) {
            (Some(r), _) => (r, false),
            (None, Some(r)) => (r, true),
            (None, None) => return false,
        };
        !rest.is_empty()
            && !rest.contains(['/', '@'])
            && rest
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b':' | b'[' | b']'))
            && (!plain || Field::lan_host(rest))
    }

    /// Whether `host[:port]` is on the person's own network: a private,
    /// loopback or link-local address, or a `.local`, `.lan` or `.home.arpa`
    /// name. A NAS there often has no certificate.
    #[must_use]
    pub fn lan_host(host_port: &str) -> bool {
        let host = match host_port.strip_prefix('[') {
            Some(v6) => match v6.split_once(']') {
                Some((h, _)) => h,
                None => return false,
            },
            None => host_port.split(':').next().unwrap_or(""),
        };
        if let Ok(ip) = host.parse::<Ipv4Addr>() {
            return ip.is_private() || ip.is_loopback() || ip.is_link_local();
        }
        if let Ok(ip) = host.parse::<Ipv6Addr>() {
            let first = ip.segments()[0];
            return ip.is_loopback() || (first & 0xfe00) == 0xfc00 || (first & 0xffc0) == 0xfe80;
        }
        let host = host.to_ascii_lowercase();
        ["local", "lan", "home.arpa"]
            .iter()
            .any(|zone| host.ends_with(&format!(".{zone}")))
    }
}

/// A setting the person can fix; the sentence names the field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Invalid {
    /// [`Field::Endpoint`].
    Endpoint,
    /// [`Field::Bucket`].
    Bucket,
    /// [`Field::Prefix`].
    Prefix,
    /// [`Field::Region`].
    Region,
    /// The access key id.
    AccessKey,
    /// No secret sent and none stored.
    SecretMissing,
    /// The secret.
    Secret,
    /// A Glacier class anywhere but AWS.
    ClassNotOnAws,
}

impl fmt::Display for Invalid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Invalid::Endpoint => {
                "the address must look like https://s3.example.org (http:// only for a host on your own network)"
            }
            Invalid::Bucket => "a bucket name has 3 to 63 lowercase letters, digits, dots and hyphens",
            Invalid::Prefix => "the folder may hold letters, digits, dots, hyphens, underscores and slashes",
            Invalid::Region => "a region has only lowercase letters, digits and hyphens, such as eu-central-1",
            Invalid::AccessKey => "the access key is missing or has characters no provider uses",
            Invalid::SecretMissing => "the secret key is missing",
            Invalid::Secret => "the secret key has characters no provider uses",
            Invalid::ClassNotOnAws => "the Glacier storage classes are AWS's; other providers take Standard",
        })
    }
}

impl std::error::Error for Invalid {}
