//! Rule 6, the workspace's lints in every member.

use crate::manifest::ManifestCheck;

#[test]
fn inheriting_the_workspace_lints_passes() {
    let toml = "[package]\nname = \"thing\"\n\n[lints]\nworkspace = true\n";
    assert_eq!(
        ManifestCheck::check(toml, true),
        [] as [crate::rule::Finding; 0]
    );
}

#[test]
fn a_missing_lints_table_fails() {
    let found = ManifestCheck::check("[package]\nname = \"thing\"\n", true);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].what(), "no `[lints] workspace = true`");
}

#[test]
fn a_crate_with_unsafe_code_cannot_inherit() {
    let bare = "[package]\nname = \"thing\"\n";
    assert_eq!(
        ManifestCheck::check(bare, false),
        [] as [crate::rule::Finding; 0]
    );
    let own = "[lints.rust]\nunsafe_code = \"allow\"\n";
    assert_eq!(ManifestCheck::check(own, false).len(), 1);
}

#[test]
fn local_lint_tables_fail() {
    let toml = "[lints.rust]\nunsafe_code = \"forbid\"\n\n[lints.clippy]\nall = \"warn\"\n";
    assert_eq!(ManifestCheck::check(toml, true).len(), 3);
    let mixed = "[lints]\nworkspace = true\nrust.unsafe_code = \"forbid\"\n";
    assert_eq!(ManifestCheck::check(mixed, true).len(), 1);
}

#[test]
fn the_workspace_keeps_no_clippy_lints() {
    let rust = "[workspace.lints.rust]\nunsafe_code = \"forbid\"\n";
    assert_eq!(ManifestCheck::check_root(rust).len(), 0);
    let clippy = "[workspace.lints.clippy]\nall = \"deny\"\n";
    assert_eq!(ManifestCheck::check_root(clippy).len(), 1);
}
