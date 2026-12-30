//! Rule 5's exception, the crates that only call a C library.

use crate::c_crate::CCrate;
use crate::member::Member;
use crate::rule::{Finding, Rule};

struct Calls;

impl Calls {
    fn library(name: Option<&str>) -> Member {
        serde_json::from_value(serde_json::json!({
            "name": "thing",
            "manifest_path": "/w/Cargo.toml",
            "targets": [],
            "metadata": { "losos": { "std": "why", "unsafe": name } },
        }))
        .unwrap()
    }

    fn sources() -> Vec<String> {
        vec![
            "//! Docs.\nmod raw;".to_owned(),
            "struct Raw; impl Raw { fn run(&self) { unsafe { } } }".to_owned(),
        ]
    }
}

#[test]
fn a_crate_that_names_its_library_may_hold_unsafe_code() {
    let mut findings = vec![
        Finding::new(Rule::UnsafeCode, "unsafe block"),
        Finding::new(Rule::Constant, "const `ONE`"),
    ];
    let member = Calls::library(Some("libpam"));
    assert_eq!(
        CCrate::check(&member, &Calls::sources()),
        [] as [Finding; 0]
    );
    CCrate::allow(&member, &mut findings);
    assert_eq!(findings, [Finding::new(Rule::Constant, "const `ONE`")]);
}

#[test]
fn every_other_crate_keeps_its_findings() {
    let mut findings = vec![Finding::new(Rule::UnsafeCode, "unsafe block")];
    CCrate::allow(&Calls::library(None), &mut findings);
    assert_eq!(findings.len(), 1);
}

#[test]
fn the_library_is_named_and_called() {
    let nameless = Calls::library(Some(" "));
    assert_eq!(CCrate::check(&nameless, &Calls::sources()).len(), 1);
    let safe = [String::from("//! Docs.\nstruct Thing;")];
    assert_eq!(
        CCrate::check(&Calls::library(Some("libpam")), &safe).len(),
        1
    );
}
