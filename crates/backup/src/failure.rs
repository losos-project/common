//! A failed job's last log line, in words a person reads.

use std::fmt;

/// restic's common refusals, read from the last line a job logged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failure {
    /// The password file does not open the repository.
    WrongPassword,
    /// The provider refused the keys.
    KeysRefused,
    /// The endpoint could not be reached.
    Unreachable,
    /// There is no such bucket.
    NoBucket,
    /// The bucket holds no repository yet.
    NoRepository,
    /// Anything else: the exit code and the line.
    Other(i32, String),
}

impl Failure {
    /// Classify a job's last log line and exit code.
    #[must_use]
    pub fn classify(code: i32, tail: &str) -> Failure {
        let lower = tail.to_ascii_lowercase();
        let has = |needles: &[&str]| needles.iter().any(|n| lower.contains(n));
        if has(&["wrong password", "no key found"]) {
            Failure::WrongPassword
        } else if has(&["access denied", "invalidaccesskeyid"]) {
            Failure::KeysRefused
        } else if has(&["no such host", "connection refused"]) {
            Failure::Unreachable
        } else if has(&["nosuchbucket", "bucket does not exist"]) {
            Failure::NoBucket
        } else if has(&["unable to open config file", "is there a repository"]) {
            Failure::NoRepository
        } else {
            Failure::Other(code, tail.to_string())
        }
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Failure::WrongPassword => f.write_str("the password does not open this backup"),
            Failure::KeysRefused => f.write_str("the bucket refused the keys"),
            Failure::Unreachable => f.write_str("the bucket's address could not be reached"),
            Failure::NoBucket => f.write_str("the bucket does not exist"),
            Failure::NoRepository => f.write_str("there is no backup in this bucket yet"),
            Failure::Other(code, tail) if tail.is_empty() => write!(f, "failed (exit {code})"),
            Failure::Other(code, tail) => write!(f, "failed (exit {code}): {tail}"),
        }
    }
}
