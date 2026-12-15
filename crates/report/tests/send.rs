//! The device flow and filing, against a script of GitHub's answers.

use std::collections::VecDeque;

use losos_report_core::{Call, FormFields, Progress, Refusal, Report, Target, Transport};
use serde_json::{Value, json};

/// Answers in order, and remembers what was asked.
struct Script {
    answers: VecDeque<(u16, Value)>,
    calls: Vec<Call>,
    waits: Vec<u64>,
    cancel_after: Option<usize>,
}

impl Script {
    fn new(answers: Vec<(u16, Value)>) -> Self {
        Self {
            answers: answers.into(),
            calls: Vec::new(),
            waits: Vec::new(),
            cancel_after: None,
        }
    }

    /// The device code GitHub hands out first, then `rest`.
    fn after_code(rest: Vec<(u16, Value)>) -> Self {
        let code = json!({"device_code": "dev", "user_code": "ABCD-1234",
            "verification_uri": "https://github.com/login/device",
            "expires_in": 900, "interval": 5});
        Self::new([vec![(200, code)], rest].concat())
    }

    /// Sends the fixture report and keeps what it said.
    fn send(&mut self) -> (Result<(), Refusal>, Vec<Progress>) {
        let target = Target::from_settings(Some("dasmatus/losos"), Some("Iv23test"), None, None)
            .expect("a target");
        let report = Report {
            title: "lososd crashed (SIGSEGV) [0badc0de]".into(),
            body: "body".into(),
            fingerprint: "0badc0de".into(),
        };
        let mut seen = Vec::new();
        let result = target.send(&report, "body", self, &mut |p| seen.push(p));
        (result, seen)
    }
}

impl Transport for Script {
    fn call(&mut self, call: &Call) -> Result<(u16, Value), String> {
        self.calls.push(call.clone());
        self.answers
            .pop_front()
            .ok_or_else(|| "no answer".to_owned())
    }

    fn wait(&mut self, secs: u64) -> bool {
        self.waits.push(secs);
        self.cancel_after.is_none_or(|n| self.waits.len() <= n)
    }
}

#[test]
fn a_new_problem_opens_an_issue_after_the_sign_in() {
    let mut script = Script::after_code(vec![
        (200, json!({"error": "authorization_pending"})),
        (200, json!({"error": "slow_down"})),
        (200, json!({"access_token": "ghu_x"})),
        (200, json!({"items": []})),
        (
            201,
            json!({"html_url": "https://github.com/dasmatus/losos/issues/7"}),
        ),
    ]);
    let (result, seen) = script.send();
    assert_eq!(result, Ok(()));
    assert_eq!(
        seen,
        vec![
            Progress::SignIn {
                uri: "https://github.com/login/device".into(),
                code: "ABCD-1234".into(),
                expires: 900
            },
            Progress::Sent {
                url: "https://github.com/dasmatus/losos/issues/7".into(),
                existing: false
            },
        ]
    );
    assert_eq!(script.waits, vec![5, 5, 10]);
    assert!(matches!(&script.calls[4], Call::Get { query, token, .. }
        if token == "ghu_x" && query[0].1.contains("in:title \"[0badc0de]\"")));
    assert!(matches!(&script.calls[5], Call::Post { url, body, .. }
        if url == "https://api.github.com/repos/dasmatus/losos/issues"
            && body["title"] == "lososd crashed (SIGSEGV) [0badc0de]"));
}

#[test]
fn the_same_problem_again_is_a_comment() {
    let mut script = Script::after_code(vec![
        (200, json!({"access_token": "ghu_x"})),
        (
            200,
            json!({"items": [{"number": 3, "title": "other [0badc0de0]"},
                               {"number": 9, "title": "lososd crashed [0badc0de]"}]}),
        ),
        (
            201,
            json!({"html_url": "https://github.com/dasmatus/losos/issues/9#c"}),
        ),
    ]);
    let (result, seen) = script.send();
    assert_eq!(result, Ok(()));
    assert!(matches!(&seen[1], Progress::Sent { existing: true, .. }));
    assert!(
        matches!(&script.calls[3], Call::Post { url, .. } if url.ends_with("/issues/9/comments"))
    );
}

#[test]
fn a_failed_search_still_opens_an_issue() {
    let mut script = Script::after_code(vec![(200, json!({"access_token": "t"}))]);
    // The search finds no answer; the issue is the next call.
    script.answers.push_back((500, Value::Null));
    script.answers.push_back((201, json!({"html_url": "u"})));
    assert_eq!(script.send().0, Ok(()));
}

#[test]
fn a_decline_a_cancel_and_a_refusal_are_said_plainly() {
    let mut script = Script::after_code(vec![(200, json!({"error": "access_denied"}))]);
    assert_eq!(script.send().0, Err(Refusal::Declined));
    assert_eq!(
        Refusal::Declined.to_string(),
        "The sign-in was declined on GitHub."
    );

    let mut script = Script::after_code(vec![]);
    script.cancel_after = Some(0);
    assert_eq!(
        script.send().0.map_err(|e| e.to_string()),
        Err("Cancelled.".into())
    );

    let mut script = Script::new(vec![(400, json!({"message": "Bad client"}))]);
    let refusal = script.send().0.map_err(|e| e.to_string());
    assert_eq!(refusal, Err("GitHub said: Bad client (400)".into()));

    let mut script = Script::after_code(vec![(200, json!({"error": "expired_token"}))]);
    assert_eq!(script.send().0, Err(Refusal::Expired));

    let mut script = Script::new(vec![]);
    assert_eq!(
        script.send().0,
        Err(Refusal::Unreachable("no answer".into()))
    );
}

#[test]
fn forms_are_escaped() {
    let fields = [("q".to_owned(), "repo:a/b \"[x]\"".to_owned())];
    assert_eq!(fields.form_encoded(), "q=repo%3Aa%2Fb%20%22%5Bx%5D%22");
}
