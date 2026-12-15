//! Filing a report once signed in: a comment on the open issue with the same
//! fingerprint, else a new issue.

use alloc::format;
use alloc::string::String;
use alloc::vec;

use serde_json::{Value, json};

use super::Sending;
use crate::{Call, Progress, Refusal, Report, Transport};

impl<T: Transport + ?Sized, P: FnMut(Progress)> Sending<'_, T, P> {
    /// The open issue whose title ends with the report's fingerprint. A
    /// search that fails only means a new issue, never a lost report.
    fn open_issue(&mut self, report: &Report, token: &str) -> Option<u64> {
        let (api, repo) = (&self.target.api, &self.target.repo);
        let suffix = format!("[{}]", report.fingerprint);
        let found = self
            .transport
            .call(&Call::Get {
                url: format!("{api}/search/issues"),
                query: vec![(
                    "q".into(),
                    format!("repo:{repo} is:issue is:open in:title \"{suffix}\""),
                )],
                token: token.into(),
            })
            .map_or(Value::Null, |(_, answer)| answer);
        found["items"]
            .as_array()?
            .iter()
            .find(|i| i["title"].as_str().is_some_and(|t| t.ends_with(&suffix)))?["number"]
            .as_u64()
    }

    /// Files `report` with `body` and says where.
    pub(super) fn file(
        &mut self,
        report: &Report,
        body: &str,
        token: String,
    ) -> Result<(), Refusal> {
        let existing = self.open_issue(report, &token);
        let (api, repo) = (&self.target.api, &self.target.repo);
        let call = match existing {
            Some(number) => Call::Post {
                url: format!("{api}/repos/{repo}/issues/{number}/comments"),
                body: json!({ "body": body }),
                token,
            },
            None => Call::Post {
                url: format!("{api}/repos/{repo}/issues"),
                body: json!({ "title": report.title, "body": body }),
                token,
            },
        };
        let (status, answer) = self.transport.call(&call)?;
        match answer["html_url"].as_str() {
            Some(url) if (200..300).contains(&status) => {
                (self.progress)(Progress::Sent {
                    url: url.into(),
                    existing: existing.is_some(),
                });
                Ok(())
            }
            _ => Err(Refusal::from_answer(status, &answer)),
        }
    }
}
