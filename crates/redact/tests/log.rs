//! What a log line loses before it leaves the box's journal.

use losos_redact::{Redactor, Source};

fn r(line: &str) -> String {
    Redactor::new(Source::Log)
        .with_literals(["c0ffee-spare-key-0001".to_owned()])
        .line(line)
}

#[test]
fn ordinary_lines_are_left_alone() {
    for line in [
        "Started lososd.service - losos appliance control daemon.",
        "rebuild 20261029120001-42-1 finished: done",
        "GET /api/state 200 3ms",
        "token rotation scheduled for tomorrow",
        "/nix/store/0c7rbz7ahsmm5kgfx1brhbpvh9cmym6p-losos-ctl-0.1.0/bin/lososd",
        "commit 4b825dc642cb6eb9a060e54bf8d69288fbee4904 pushed",
        "password policy: at least 12 characters",
        "env npm_config_registry_url=x npm_config_user_agent_string",
    ] {
        assert_eq!(r(line), line, "{line}");
    }
}

#[test]
fn the_spare_key_is_hidden_wherever_it_is() {
    assert_eq!(r("key is c0ffee-spare-key-0001!"), "key is [hidden]!");
    let hex = "a".repeat(64);
    assert_eq!(r(&format!("admin token {hex}")), "admin token [hidden]");
}

#[test]
fn short_literals_are_left_out() {
    let short = Redactor::new(Source::Log).with_literals(["abc".to_owned()]);
    assert_eq!(short.line("abc def"), "abc def");
}

#[test]
fn named_values_are_hidden() {
    assert_eq!(r("password=hunter2 next"), "password=[hidden] next");
    assert_eq!(r("client_secret: abc123"), "client_secret: [hidden]");
    assert_eq!(
        r(r#"{"token":"abc","user":"m"}"#),
        r#"{"token":"[hidden]","user":"m"}"#
    );
    assert_eq!(r("SMTP_PASSWORD=x&y"), "SMTP_PASSWORD=[hidden]&y");
    assert_eq!(r("session_id=42"), "session_id=[hidden]");
}

#[test]
fn headers_and_addresses_are_hidden() {
    assert_eq!(
        r("Authorization: Bearer abcdefgh123"),
        "Authorization: Bearer [hidden]"
    );
    assert_eq!(r("Basic bWF0dXM6aHVudGVyMg=="), "Basic [hidden]");
    assert_eq!(r("Cookie: a=b; c=d"), "Cookie: [hidden]");
    assert_eq!(
        r("cloning https://matus:s3cret@git.example/x.git"),
        "cloning https://matus:[hidden]@git.example/x.git"
    );
}

#[test]
fn fields_named_like_a_scheme_are_left_alone() {
    for line in [
        "plugin loaded plugin=basic routes=12 ms=22453",
        "auth=bearer realm=losos.local",
        "checked token expiry_seconds=3600",
    ] {
        assert_eq!(r(line), line);
    }
    assert_eq!(
        r("Authorization: Basic bWF0dXM6aHVudGVyMg=="),
        "Authorization: Basic [hidden]"
    );
}

#[test]
fn known_tokens_are_hidden() {
    assert_eq!(
        r("used losos_pat_0123456789abcdef"),
        "used losos_pat_[hidden]"
    );
    assert_eq!(
        r("ghp_ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789"),
        "ghp_[hidden]"
    );
    assert_eq!(r("key sk_live_51Habcdefgh"), "key sk_live_[hidden]");
    assert_eq!(r("authelia_at_abcdefghij.k"), "authelia_at_[hidden].k");
    assert_eq!(
        r("jwt eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiJtIn0.c2lnbmF0dXJl"),
        "jwt [hidden]"
    );
    assert_eq!(
        r("blob 3q2+7wABAgMEBQYHCAkKCwwNDg8QERITFBUWFxgZGhscHR4f done"),
        "blob [hidden] done"
    );
}

#[test]
fn key_blocks_are_hidden() {
    let pem = "-----BEGIN PRIVATE KEY-----\nMIIabc\n-----END PRIVATE KEY-----";
    assert_eq!(r(&format!("got {pem} ok")), "got [hidden] ok");
    assert_eq!(r("-----BEGIN PGP MESSAGE-----\nhQEMA"), "[hidden]");
}

#[test]
fn escape_sequences_and_controls_go() {
    assert_eq!(r("\x1b[31mred\x1b[0m\x07 bell\tok"), "red bell\tok");
}
