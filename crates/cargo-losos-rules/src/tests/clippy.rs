//! `--clippy`: what reaches Clippy, and what a clippy.toml may say.

use crate::clippy::{ClippyRules, ClippyRun};

#[test]
fn the_denied_lints_come_last() {
    let arguments = ["--workspace".to_owned(), "--all-targets".to_owned()];
    let run = ClippyRun::new(&arguments).expect("plain arguments");
    assert_eq!(
        run.command_line().join(" "),
        "clippy --workspace --all-targets -- -D warnings -D clippy::all -D clippy::pedantic \
         -D clippy::perf -D clippy::too_many_lines"
    );
}

#[test]
fn a_caller_sets_no_lints() {
    let arguments = ["--", "-A", "clippy::all"].map(str::to_owned);
    assert!(ClippyRun::new(&arguments).is_err());
}

#[test]
fn a_clippy_toml_holds_names_and_nothing_else() {
    let names = "# a = comment\ndoc-valid-idents = [\n    \"..\",\n    \"LosOS\",\n]\n";
    assert_eq!(ClippyRules::foreign_setting(names), None);
    for loosened in [
        "too-many-lines-threshold = 500\n",
        "\"too-many-lines-threshold\" = 500\n",
        "doc-valid-idents = []\n  msrv = \"1.60\"\n",
    ] {
        assert!(
            ClippyRules::foreign_setting(loosened).is_some(),
            "{loosened}"
        );
    }
}
