//! journalctl's arguments, its output and the pages made of it.

use losos_logs::{Entry, Journal, Query, Redactor, Span, Units};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

fn query() -> Query {
    Query {
        units: Units::Named(vec!["lososd.service".into()]),
        priority: 6,
        span: Some(Span::Boot),
        text: String::new(),
        before: None,
        after: None,
        until_usec: None,
        limit: 200,
    }
}

#[test]
fn newest_first_unless_following() {
    let a = query().args();
    assert!(a.contains(&"--reverse".to_string()));
    assert!(a.contains(&"--priority=6".to_string()));
    assert!(a.contains(&"--boot=0".to_string()));
    assert!(a.contains(&"--unit=lososd.service".to_string()));
    assert!(!a.iter().any(|s| s.starts_with("--grep")));

    let mut q = query();
    q.before = Some("s=1;i=2".into());
    let a = q.args();
    assert!(a.contains(&"--reverse".to_string()));
    assert!(a.contains(&"--after-cursor=s=1;i=2".to_string()));

    let mut q = query();
    q.after = Some("s=1;i=3".into());
    let a = q.args();
    assert!(!a.contains(&"--reverse".to_string()));
    assert!(a.contains(&"--after-cursor=s=1;i=3".to_string()));

    let mut q = query();
    q.units = Units::Kernel;
    q.span = Some(Span::Week);
    q.until_usec = Some(1_000_000_001);
    let a = q.args();
    assert!(a.contains(&"_TRANSPORT=kernel".to_string()));
    assert!(a.contains(&"--since=-7d".to_string()));
    assert!(a.contains(&"--until=@1001".to_string()));
}

#[test]
fn cursors_are_checked() {
    assert!(Query::cursor("s=0f;i=1a2;b=ff;m=3;t=4;x=5"));
    for bad in ["", "s=", "s=zz", "--unit=x", "s=1 i=2", "ss=1"] {
        assert!(!Query::cursor(bad), "{bad}");
    }
}

#[test]
fn entries_say_who_wrote_them() {
    let r = Redactor::new(losos_redact::Source::Log);
    let e = Entry::parse(
        r#"{"__CURSOR":"s=1;i=2","__REALTIME_TIMESTAMP":"1761739201000000","MESSAGE":"up","PRIORITY":"6","_SYSTEMD_UNIT":"lososd.service","_PID":"42"}"#,
        &r,
    )
    .unwrap();
    assert_eq!(
        (e.unit.as_str(), e.pid, e.priority, e.message.as_str()),
        ("lososd.service", Some(42), 6, "up")
    );
    let e = Entry::parse(
        r#"{"__CURSOR":"c","__REALTIME_TIMESTAMP":"1","MESSAGE":"Started x.","PRIORITY":"6","_SYSTEMD_UNIT":"init.scope","UNIT":"lososd.service","_PID":"1"}"#,
        &r,
    )
    .unwrap();
    assert_eq!(e.unit, "lososd.service");
    let e = Entry::parse(
        r#"{"__CURSOR":"c","__REALTIME_TIMESTAMP":"1","MESSAGE":[104,105,255],"PRIORITY":"3","_TRANSPORT":"kernel"}"#,
        &r,
    )
    .unwrap();
    assert_eq!((e.unit.as_str(), e.pid, e.priority), ("kernel", None, 3));
    assert_eq!(e.message, "hi\u{fffd}");
    let e = Entry::parse(
        r#"{"__CURSOR":"c","__REALTIME_TIMESTAMP":"1","MESSAGE":"password=x","SYSLOG_IDENTIFIER":"sudo"}"#,
        &r,
    )
    .unwrap();
    assert_eq!(
        (e.unit.as_str(), e.message.as_str()),
        ("sudo", "password=[hidden]")
    );
    assert!(Entry::parse("not json", &r).is_none());
    assert!(Entry::parse(r#"{"MESSAGE":"no cursor"}"#, &r).is_none());
}

#[test]
fn a_line_of_text() {
    let e = Entry {
        cursor: "c".into(),
        usec: 0,
        unit: "lososd.service".into(),
        pid: Some(7),
        priority: 3,
        message: "one\ntwo".into(),
    };
    let t = e.text();
    assert!(t.ends_with(" lososd.service[7] err: one\n    two\n"), "{t}");
}

/// A stand-in journalctl that prints `lines`, newest first.
fn fake(dir: &Path, lines: &[String]) -> Journal {
    let data = dir.join("lines");
    std::fs::write(&data, lines.join("\n") + "\n").unwrap();
    script(dir, &format!("#!/bin/sh\ncat {}\n", data.display()))
}

fn script(dir: &Path, body: &str) -> Journal {
    let bin: PathBuf = dir.join("journalctl");
    std::fs::write(&bin, body).unwrap();
    std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
    Journal::new(bin)
}

fn entry(i: u32, message: &str) -> String {
    format!(
        r#"{{"__CURSOR":"s=1;i={i:x}","__REALTIME_TIMESTAMP":"{}","MESSAGE":"{message}","PRIORITY":"6","_SYSTEMD_UNIT":"lososd.service"}}"#,
        1_761_739_200_000_000u64 + u64::from(i)
    )
}

#[test]
fn a_page_is_oldest_first_with_the_way_back() {
    let dir = tempfile::tempdir().unwrap();
    let lines: Vec<String> = (0..5)
        .rev()
        .map(|i| entry(i, &format!("line {i}")))
        .collect();
    let journal = fake(dir.path(), &lines);
    let mut q = query();
    q.limit = 3;
    let page = journal
        .read(&q, &Redactor::new(losos_redact::Source::Log))
        .unwrap();
    let got: Vec<&str> = page.entries.iter().map(|e| e.message.as_str()).collect();
    assert_eq!(got, ["line 2", "line 3", "line 4"]);
    assert_eq!(page.older.as_deref(), Some("s=1;i=2"));
    assert_eq!(page.newer.as_deref(), Some("s=1;i=4"));
    q.limit = 10;
    let page = journal
        .read(&q, &Redactor::new(losos_redact::Source::Log))
        .unwrap();
    assert_eq!(page.entries.len(), 5);
    assert_eq!(page.older, None);
}

#[test]
fn the_text_filter_never_sees_a_secret() {
    let dir = tempfile::tempdir().unwrap();
    let lines = vec![entry(2, "password=hunter2"), entry(1, "hunter2 alone")];
    let journal = fake(dir.path(), &lines);
    let mut q = query();
    q.text = "HUNTER2".into();
    let page = journal
        .read(&q, &Redactor::new(losos_redact::Source::Log))
        .unwrap();
    let got: Vec<&str> = page.entries.iter().map(|e| e.message.as_str()).collect();
    assert_eq!(got, ["hunter2 alone"]);
}

#[test]
fn following_keeps_its_place() {
    let dir = tempfile::tempdir().unwrap();
    let journal = fake(dir.path(), &[]);
    let mut q = query();
    q.after = Some("s=1;i=9".into());
    let page = journal
        .read(&q, &Redactor::new(losos_redact::Source::Log))
        .unwrap();
    assert_eq!(page.entries.len(), 0);
    assert_eq!(page.newer.as_deref(), Some("s=1;i=9"));
}

#[test]
fn a_failure_says_why() {
    let dir = tempfile::tempdir().unwrap();
    let journal = script(
        dir.path(),
        "#!/bin/sh\necho 'No journal files were opened' >&2\nexit 1\n",
    );
    let err = journal
        .read(&query(), &Redactor::new(losos_redact::Source::Log))
        .unwrap_err();
    assert_eq!(err, "No journal files were opened");
    let mut q = query();
    q.span = Some(Span::Previous);
    let journal = script(dir.path(), "#!/bin/sh\necho 'no such boot' >&2\nexit 1\n");
    let page = journal
        .read(&q, &Redactor::new(losos_redact::Source::Log))
        .unwrap();
    assert_eq!(page.entries.len(), 0);
}
