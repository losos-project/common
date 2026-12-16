//! Units, reports and restic's refusals.

use losos_backup::{Failure, Kind, Report};

#[test]
fn each_job_has_its_own_unit() {
    assert_eq!(Kind::Backup.unit("losos", "a1"), "losos-backup-a1");
    assert_eq!(Kind::Restore.unit("losos", "b2"), "losos-restore-b2");
}

#[test]
fn a_report_needs_a_snapshot_id() {
    let ok = r#"{"time":1700000000,"snapshot":"0a1b2c3d","files":3,"bytes":42}"#;
    assert_eq!(Report::parse(ok).unwrap().files, 3);
    assert!(Report::parse(r#"{"time":1,"snapshot":""}"#).is_none());
    assert!(Report::parse(r#"{"time":1,"snapshot":"zz"}"#).is_none());
    assert!(Report::parse("not json").is_none());
}

#[test]
fn restics_refusals_are_said_plainly() {
    let said = |tail: &str| Failure::classify(1, tail).to_string();
    assert_eq!(
        said("Fatal: wrong password or no key found"),
        "the password does not open this backup"
    );
    assert_eq!(said("Access Denied."), "the bucket refused the keys");
    assert_eq!(
        said("dial tcp: lookup s3.x: no such host"),
        "the bucket's address could not be reached"
    );
    assert_eq!(said("NoSuchBucket"), "the bucket does not exist");
    assert_eq!(
        said("Fatal: unable to open config file: Stat: 404"),
        "there is no backup in this bucket yet"
    );
    assert_eq!(said("boom"), "failed (exit 1): boom");
    assert_eq!(Failure::classify(2, "").to_string(), "failed (exit 2)");
}
