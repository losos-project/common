//! What is old, what is allowed, and what is new.

use crate::design::record::{Record, Standing};
use crate::design::rule::DesignRule;

fn record() -> Record {
    serde_json::from_value(serde_json::json!({
        "allowed": {
            "a/theme/": { "fixed-color": { "why": "the palettes are defined here" } },
            "a/kit.rs": { "gray-text": { "why": "an app's description", "most": 1 } },
            "a/menu.rs": { "gray-text": { "why": " " } },
            "a/table.rs": { "grey-text": { "why": "a typing mistake" } }
        },
        "old": { "a/kit.rs": { "gray-text": 2 } }
    }))
    .expect("a record")
}

#[test]
fn old_and_allowed_add_up() {
    let record = record();
    let gray = |now| record.standing("a/kit.rs", DesignRule::GrayText, now);
    assert_eq!(gray(3), Standing::Kept);
    assert_eq!(gray(4), Standing::Over { may: 3 });
    assert_eq!(gray(1), Standing::Under { may: 3 });
    assert_eq!(record.uncovered("a/kit.rs", DesignRule::GrayText, 3), 2);
    assert_eq!(record.uncovered("a/kit.rs", DesignRule::GrayText, 1), 0);
}

#[test]
fn a_folder_may_be_allowed_without_a_number() {
    let record = record();
    let color = |file| record.standing(file, DesignRule::FixedColor, 9);
    assert_eq!(color("a/theme/salmon.rs"), Standing::Kept);
    assert_eq!(color("a/themed.rs"), Standing::Over { may: 0 });
}

#[test]
fn an_allowance_needs_a_reason_and_a_rule() {
    let faults: Vec<_> = record().faults().collect();
    assert_eq!(
        faults,
        [
            "a/menu.rs may break gray-text, without a reason",
            "there is no rule grey-text"
        ]
    );
}
