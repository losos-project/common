//! The ratchet: counts may fall, never rise, never appear.

use std::collections::BTreeMap;

use crate::baseline::{Baseline, Counts, Verdict};
use crate::rule::Rule;

fn recorded() -> Baseline {
    serde_json::from_value(serde_json::json!({
        "baseline": { "old.rs": { "constant": 2, "free-function": 1 } }
    }))
    .expect("a baseline")
}

#[test]
fn verdicts_follow_the_record() {
    let baseline = recorded();
    assert_eq!(baseline.verdict("old.rs", Rule::Constant, 2), Verdict::Kept);
    assert_eq!(
        baseline.verdict("old.rs", Rule::Constant, 3),
        Verdict::Grew { was: 2 }
    );
    assert_eq!(
        baseline.verdict("old.rs", Rule::Constant, 1),
        Verdict::Fell { was: 2 }
    );
    assert_eq!(
        baseline.verdict("old.rs", Rule::ShortName, 1),
        Verdict::Grew { was: 0 }
    );
    assert_eq!(baseline.verdict("new.rs", Rule::Constant, 1), Verdict::New);
    assert_eq!(baseline.verdict("new.rs", Rule::Constant, 0), Verdict::Kept);
}

#[test]
fn lowering_never_raises_or_adds() {
    let mut baseline = recorded();
    let found = BTreeMap::from([
        (
            "old.rs".to_owned(),
            Counts::from([("constant".to_owned(), 5)]),
        ),
        (
            "new.rs".to_owned(),
            Counts::from([("constant".to_owned(), 1)]),
        ),
    ]);
    assert_eq!(baseline.lower(&found), 0);
    assert_eq!(
        baseline.recorded()["old.rs"],
        Counts::from([("constant".to_owned(), 2)])
    );
    assert!(!baseline.recorded().contains_key("new.rs"));
    assert_eq!(baseline.lower(&BTreeMap::new()), 1);
    assert!(baseline.recorded().is_empty());
}

#[test]
fn a_rule_that_keeps_nothing_is_counted_only_while_it_is_adopted() {
    let strict = recorded();
    assert!(strict.counts(Rule::Constant));
    assert!(!strict.counts(Rule::AllowAttribute));
    let adopting: Baseline = serde_json::from_value(serde_json::json!({
        "adopting": ["allow-attribute"]
    }))
    .expect("a baseline");
    assert!(adopting.counts(Rule::AllowAttribute));
    assert!(!adopting.counts(Rule::UnsafeCode));
    assert!(
        Rule::all()
            .into_iter()
            .all(|rule| Baseline::fresh().counts(rule))
    );
}
