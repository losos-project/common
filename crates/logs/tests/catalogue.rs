//! The unit list and what a `unit=` resolves to.

use losos_logs::{Catalogue, Units};
use std::path::Path;

fn list() -> Catalogue {
    serde_json::from_str(
        r#"{"sources":[
            {"id":"lososd","units":["lososd.service"]},
            {"id":"rebuilds","units":["losos-rebuild-*.service","nixos-upgrade.service"]},
            {"id":"cloud","units":["losos-cloud.service","lososd.service"]},
            {"id":"kernel","kernel":true}
        ]}"#,
    )
    .unwrap()
}

#[test]
fn ids_end_with_the_two_wide_ones() {
    assert_eq!(
        list().ids(),
        [
            "lososd",
            "rebuilds",
            "cloud",
            "kernel",
            "losos",
            "everything"
        ]
    );
}

#[test]
fn a_source_a_name_or_nothing() {
    let c = list();
    assert_eq!(
        c.resolve("rebuilds"),
        Some(Units::Named(vec![
            "losos-rebuild-*.service".into(),
            "nixos-upgrade.service".into()
        ]))
    );
    assert_eq!(c.resolve("kernel"), Some(Units::Kernel));
    assert_eq!(c.resolve("everything"), Some(Units::All));
    assert_eq!(
        c.resolve("losos"),
        Some(Units::Named(vec![
            "lososd.service".into(),
            "losos-rebuild-*.service".into(),
            "nixos-upgrade.service".into(),
            "losos-cloud.service".into()
        ]))
    );
    assert_eq!(
        c.resolve("systemd-networkd.service"),
        Some(Units::Named(vec!["systemd-networkd.service".into()]))
    );
    assert_eq!(
        c.resolve("getty@tty1.service"),
        Some(Units::Named(vec!["getty@tty1.service".into()]))
    );
    for bad in ["*", "-f", "a b", "../x", "", "losos-*.service", "x;y"] {
        assert_eq!(c.resolve(bad), None, "{bad}");
    }
}

#[test]
fn a_missing_list_is_an_error_and_the_caller_picks_the_fallback() {
    assert!(Catalogue::load(Path::new("/nonexistent/log-units.json")).is_err());
    let c = Catalogue::single("lososd", "lososd.service");
    assert_eq!(c.ids(), ["lososd", "losos", "everything"]);
}

#[test]
fn a_list_on_disk_is_read() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("units.json");
    std::fs::write(&path, r#"{"sources":[{"id":"k","kernel":true}]}"#).unwrap();
    assert_eq!(
        Catalogue::load(&path).unwrap().resolve("k"),
        Some(Units::Kernel)
    );
    std::fs::write(&path, "nope").unwrap();
    assert!(Catalogue::load(&path).is_err());
}
