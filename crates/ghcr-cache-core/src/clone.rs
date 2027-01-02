//! A copy of the store's keys, as the commands that would write them again.

use alloc::{
    string::{String, ToString},
    vec::Vec,
};

use crate::{config::Config, counters::Counter, moment::Moment, store::Reply};

/// One part of what the proxy keeps in the store, copied on its own so that
/// what did not change is not sent again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClonePart {
    object: &'static str,
    questions: Vec<Vec<String>>,
}

impl ClonePart {
    /// The totals, the last hour and day, the demand and the bucket's traffic.
    /// Other programs' keys in the same store are none of the proxy's.
    #[must_use]
    pub fn all(config: &Config, now: u64) -> [ClonePart; 5] {
        let totals = config.store_key("");
        let names = Counter::all().map(|(_counter, name)| name);
        let fields = names.into_iter().chain(["since"]);
        let month = Moment::at(now).month();
        [
            ClonePart {
                object: "clone/totals",
                questions: fields.map(|field| Self::field(&totals, field)).collect(),
            },
            ClonePart {
                object: "clone/hour",
                questions: Vec::from([Self::text(&config.store_key(":hour"))]),
            },
            ClonePart {
                object: "clone/day",
                questions: Vec::from([Self::text(&config.store_key(":day"))]),
            },
            ClonePart {
                object: "clone/demand",
                questions: Vec::from([Self::text(&config.store_key(":demand"))]),
            },
            ClonePart {
                object: "clone/traffic",
                questions: Vec::from([Self::field(&config.store_key(":traffic"), &month)]),
            },
        ]
    }

    /// The name of the copy.
    #[must_use]
    pub fn object(&self) -> &'static str {
        self.object
    }

    /// What to ask the store.
    #[must_use]
    pub fn questions(&self) -> &[Vec<String>] {
        &self.questions
    }

    /// The copy, given the store's answers. None when it had nothing.
    #[must_use]
    pub fn copy(&self, answers: &[Reply]) -> Option<String> {
        let commands: Vec<Vec<&str>> = self
            .questions
            .iter()
            .zip(answers)
            .filter_map(|(question, answer)| match (&question[..], answer) {
                ([_get, key, field], Reply::Text(value)) => {
                    Some(Vec::from(["HSET", key, field, value]))
                }
                ([_get, key], Reply::Text(value)) => {
                    Some(Vec::from(["SET", key, value, "EX", "604800"]))
                }
                _ => None,
            })
            .collect();
        if commands.is_empty() {
            return None;
        }
        serde_json::to_string(&commands).ok()
    }

    /// The commands of a copy: only those that write this part's own keys.
    #[must_use]
    pub fn commands(&self, copy: &str) -> Vec<Vec<String>> {
        let commands: Vec<Vec<String>> = serde_json::from_str(copy).unwrap_or_default();
        let ours = |command: &Vec<String>| {
            let writes = matches!(command.first().map(String::as_str), Some("HSET" | "SET"));
            let key = command.get(1);
            writes && self.questions.iter().any(|asked| asked.get(1) == key)
        };
        commands.into_iter().filter(ours).collect()
    }

    fn field(key: &str, field: &str) -> Vec<String> {
        ["HGET", key, field].map(ToString::to_string).into()
    }

    fn text(key: &str) -> Vec<String> {
        ["GET", key].map(ToString::to_string).into()
    }
}
