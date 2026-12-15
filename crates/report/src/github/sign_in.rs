//! GitHub's device flow: a code for the person to enter, then polls until
//! they have, which hands back a token for this one report.

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;
use alloc::vec;

use serde_json::Value;

use super::Sending;
use crate::{Call, Progress, Refusal, Transport};

/// What one poll for the token answered.
enum Poll {
    Token(String),
    /// The person has not entered the code yet.
    Pending,
    /// GitHub asks for five seconds more between polls.
    SlowDown,
    Refused(Refusal),
}

impl Poll {
    fn read(status: u16, answer: &Value) -> Self {
        if let Some(token) = answer["access_token"].as_str() {
            return Self::Token(token.to_owned());
        }
        match answer["error"].as_str() {
            Some("authorization_pending") => Self::Pending,
            Some("slow_down") => Self::SlowDown,
            Some("access_denied") => Self::Refused(Refusal::Declined),
            Some("expired_token") => Self::Refused(Refusal::Expired),
            _ => Self::Refused(answer["error_description"].as_str().map_or_else(
                || Refusal::from_answer(status, answer),
                |why| Refusal::Said {
                    message: why.into(),
                    status: None,
                },
            )),
        }
    }
}

impl<T: Transport + ?Sized, P: FnMut(Progress)> Sending<'_, T, P> {
    /// Asks for a code, shows it, and polls until the person enters it.
    pub(super) fn sign_in(&mut self) -> Result<String, Refusal> {
        let login = &self.target.login;
        let client_id = self.target.client_id.clone();
        let (status, code) = self.transport.call(&Call::Form {
            url: format!("{login}/login/device/code"),
            fields: vec![("client_id".into(), client_id.clone())],
        })?;
        let (Some(device), Some(user_code), Some(uri)) = (
            code["device_code"].as_str(),
            code["user_code"].as_str(),
            code["verification_uri"].as_str(),
        ) else {
            return Err(Refusal::from_answer(status, &code));
        };
        let expires = code["expires_in"].as_u64().unwrap_or(900);
        (self.progress)(Progress::SignIn {
            uri: uri.into(),
            code: user_code.into(),
            expires,
        });
        let poll = Call::Form {
            url: format!("{login}/login/oauth/access_token"),
            fields: vec![
                ("client_id".into(), client_id),
                ("device_code".into(), device.into()),
                (
                    "grant_type".into(),
                    "urn:ietf:params:oauth:grant-type:device_code".into(),
                ),
            ],
        };
        let mut interval = code["interval"].as_u64().unwrap_or(5).max(1);
        let mut waited = 0;
        loop {
            if !self.transport.wait(interval) {
                return Err(Refusal::Cancelled);
            }
            waited += interval;
            if waited > expires {
                return Err(Refusal::Expired);
            }
            let (status, answer) = self.transport.call(&poll)?;
            match Poll::read(status, &answer) {
                Poll::Token(token) => return Ok(token),
                Poll::Pending => {}
                Poll::SlowDown => interval += 5,
                Poll::Refused(refusal) => return Err(refusal),
            }
        }
    }
}
