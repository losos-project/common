//! Why a report was not sent, in words for the person.

use alloc::string::String;
use core::fmt;

use serde_json::Value;

/// Why sending stopped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// The caller's [`Transport`](crate::Transport) could not reach GitHub.
    Unreachable(String),
    /// The person cancelled while the code was waiting.
    Cancelled,
    /// The person declined the sign-in on GitHub.
    Declined,
    /// The code expired before it was entered.
    Expired,
    /// GitHub refused, in its own words, with the status when it gave one.
    Said {
        message: String,
        status: Option<u16>,
    },
    /// GitHub refused without words.
    Answered(u16),
}

impl Refusal {
    /// GitHub's own words for a refused request, or its status.
    pub(crate) fn from_answer(status: u16, answer: &Value) -> Self {
        answer["message"]
            .as_str()
            .map_or(Self::Answered(status), |message| Self::Said {
                message: message.into(),
                status: Some(status),
            })
    }
}

impl From<String> for Refusal {
    fn from(why: String) -> Self {
        Self::Unreachable(why)
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreachable(why) => f.write_str(why),
            Self::Cancelled => f.write_str("Cancelled."),
            Self::Declined => f.write_str("The sign-in was declined on GitHub."),
            Self::Expired => f.write_str(
                "The code expired before it was entered. Send the report again for a new one.",
            ),
            Self::Said {
                message,
                status: Some(status),
            } => {
                write!(f, "GitHub said: {message} ({status})")
            }
            Self::Said {
                message,
                status: None,
            } => write!(f, "GitHub said: {message}"),
            Self::Answered(status) => write!(f, "GitHub answered {status}"),
        }
    }
}
