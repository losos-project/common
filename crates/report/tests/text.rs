//! Fingerprints, redaction and the pieces of a report's text.

use losos_report_core::{LogLines, Report, ReportText, Source};

#[test]
fn the_same_failure_on_two_machines_has_one_fingerprint() {
    assert_eq!(
        "Failed to create   new partition '/dev/nvme0n1p2': busy (16)".normalised(),
        "failed to create new partition '/dev/#': busy (#)"
    );
    assert_eq!(
        "Failed to mount /dev/sda2 after 10 s".fingerprint_in("Partitioning the disk"),
        "Failed to mount /dev/vda2 after 30 s".fingerprint_in("Partitioning the disk"),
    );
    assert_ne!("x".fingerprint_in("a"), "x".fingerprint_in("b"));
    assert_eq!("b".fingerprint_in("a").len(), 8);
    assert_eq!("losos-app@3.service".unit_template(), "losos-app@.service");
    assert_eq!("lososd.service".unit_template(), "lososd.service");
}

#[test]
fn addresses_and_names_are_taken_out_and_the_rest_left() {
    let none: &[String] = &[];
    assert_eq!(
        "eth0 52:54:00:12:34:56 got 10.0.2.15/24 via 10.0.2.2.".redacted(none),
        "eth0 [MAC] got [IP]/24 via [IP]."
    );
    let kept = "GET http://127.0.0.1:8787/nix-cache-info (2.6.1, v10.0.2)";
    assert_eq!(kept.redacted(none), kept);
    assert_eq!("time 12:30:01 ok".redacted(none), "time 12:30:01 ok");
    assert_eq!(
        "from fe80::5054:ff:fe12:3456 and [2001:db8::1]:443, ::1 stays".redacted(none),
        "from [IP] and [[IP]]:443, ::1 stays"
    );
    assert_eq!(
        "mail to eva@example.org failed".redacted(none),
        "mail to [e-mail] failed"
    );
    assert_eq!(
        "boot 0123456789abcdef0123456789abcdef01 at abcdefghijklmnopqrstuvwxyz234567abcdefghijklmnopqrstuvwx.onion"
            .redacted(none),
        "boot [hex] at [hidden address]"
    );
    let private = ["Kitchen-Box".to_owned(), "eva".to_owned()];
    assert_eq!(
        "kitchen-box.local: eva signed in; evangelist stays".redacted(&private),
        "[name].local: [name] signed in; evangelist stays"
    );
    assert_eq!(
        "app-derisk-org.foo@2.service and losos-podman-app@immich.service".redacted(none),
        "app-derisk-org.foo@2.service and losos-podman-app@immich.service"
    );
    let product = ["losos".to_owned(), "eva".to_owned()];
    assert_eq!(
        "losos.local eva-sync.service".redacted(&product),
        "losos.local eva-sync.service"
    );
    // A store path keeps its hash: it is not hex.
    let store = "/nix/store/3x9fvq9l1mbrqwkx7cp5ld5n0q1z1d2s-lososd/bin/lososd";
    assert_eq!(store.redacted(none), store);
}

#[test]
fn an_address_in_a_url_is_taken_out() {
    let private = ["eva".to_owned()];
    for (line, expected) in [
        ("GET http://10.0.0.2:80/x", "GET http://[IP]:80/x"),
        ("ssh://eva@10.0.0.2/x", "ssh://[name]@[IP]/x"),
        ("http://[fe80::1]:80/x", "http://[[IP]]:80/x"),
        ("http://abc.onion:80/x", "http://[hidden address]:80/x"),
        ("https://example.org/10.0", "https://example.org/10.0"),
    ] {
        assert_eq!(line.redacted(&private), expected);
    }
}

#[test]
fn passwords_and_keys_are_taken_out() {
    let none: &[String] = &[];
    assert_eq!(
        "curl --password hunter2 http://10.0.0.2".redacted(none),
        "curl --password [hidden] http://[IP]"
    );
    assert_eq!(
        r#"{"client_secret":"correct horse","unit":"a.service"}"#.redacted(none),
        r#"{"client_secret":"[hidden]","unit":"a.service"}"#
    );
    assert_eq!(
        "Authorization: Bearer abcdefgh123".redacted(none),
        "Authorization: Bearer [hidden]"
    );
}

#[test]
fn a_note_goes_first_under_its_heading() {
    let report = Report {
        title: "t".into(),
        body: "body".into(),
        fingerprint: "00000000".into(),
    };
    assert_eq!(
        report.with_note("From the person using it:", "It froze\nagain"),
        "**From the person using it:**\n\n> It froze\n> again\n\nbody"
    );
    assert_eq!(report.with_note("x", "  "), "body");
}

#[test]
fn long_output_keeps_its_newest_lines() {
    let lines: Vec<String> = (0..100).map(|i| format!("line {i}")).collect();
    let block = lines.fenced(40);
    assert!(block.contains("earlier lines left out"));
    assert!(block.contains("line 99"));
    assert!(!block.contains("line 0\n"));
    assert_eq!(["a".to_owned()].counted(), "1 line");
    assert_eq!(lines.counted(), "100 lines");
    assert_eq!(Vec::<String>::new().details("x", 10), "");
    assert!(["````".to_owned()].fenced(100).contains("` ` ` `"));
    assert_eq!("Abc\ndef".first_line_within(2), "Ab…");
    assert_eq!("Installing".lower_first(), "installing");
    assert!(
        Source::Desktop
            .footer("0badc0de", "problem")
            .contains("Sent from LosOS Desktop. Fingerprint 0badc0de")
    );
}
