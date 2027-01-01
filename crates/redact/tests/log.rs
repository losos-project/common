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
    assert_eq!(r("password=-x1 next"), "password=[hidden] next");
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

#[test]
fn a_quoted_value_goes_whole() {
    assert_eq!(
        r(r#"password="correct horse" user=m"#),
        r#"password="[hidden]" user=m"#
    );
    assert_eq!(
        r("{'password': 'correct horse', 'user': 'm'}"),
        "{'password': '[hidden]', 'user': 'm'}"
    );
    assert_eq!(
        r(r#"{"secret":"a\"b c","user":"m"}"#),
        r#"{"secret":"[hidden]","user":"m"}"#
    );
    assert_eq!(
        r(r#"Login { password: Some("correct horse"), user: "m" }"#),
        r#"Login { password: Some("[hidden]"), user: "m" }"#
    );
    // JSON inside a JSON string, as a service logs a request's body.
    assert_eq!(
        r(r#"{"body":"{\"password\":\"correct horse\",\"user\":\"m\"}"}"#),
        r#"{"body":"{\"password\":\"[hidden]\",\"user\":\"m\"}"}"#
    );
    // Cut off before its closing quote.
    assert_eq!(r(r#"password="correct hor"#), r#"password="[hidden]"#);
    assert_eq!(
        r(r#"{"password":"","user":"m"}"#),
        r#"{"password":"","user":"m"}"#
    );
}

#[test]
fn a_value_after_an_option_is_hidden() {
    assert_eq!(
        r("run: tool --password hunter2 --user m"),
        "run: tool --password [hidden] --user m"
    );
    assert_eq!(
        r("tool --api-key 'a b' --user m"),
        "tool --api-key '[hidden]' --user m"
    );
    for line in [
        "tool --password-file /run/key --user m",
        "tool --token --user m",
    ] {
        assert_eq!(r(line), line);
    }
}

#[test]
fn an_at_sign_in_a_password_hides_no_less() {
    assert_eq!(
        r("dial postgres://app:p@ss@db.example/x"),
        "dial postgres://app:[hidden]@db.example/x"
    );
    assert_eq!(
        r("dial postgres://app:p?s#s@db.example/x"),
        "dial postgres://app:[hidden]@db.example/x"
    );
}

#[test]
fn cookies_in_json_are_hidden() {
    assert_eq!(r(r#"{"cookie":"a=b; c=d"}"#), r#"{"cookie":"[hidden]"#);
}

#[test]
fn a_store_path_keeps_its_name() {
    let line = "/nix/store/0c7rbz7ahsmm5kgfx1brhbpvh9cmym6p-NetworkManager-1.52.0/bin/nmcli";
    assert_eq!(r(line), line);
}

#[test]
fn hiding_twice_changes_nothing() {
    for line in [
        r#"password="correct horse" user=m"#,
        "tool --password hunter2 --user m",
        "dial postgres://app:p@ss@db.example/x",
        "password=hunter2 next",
    ] {
        assert_eq!(r(&r(line)), r(line));
    }
}
