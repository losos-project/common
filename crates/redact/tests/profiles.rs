//! How the source, the kinds and the replacement change what is found.

use losos_redact::{Found, Kind, Redactor, Source};

const OCR_TOKEN: &str = "ghp R8x2Ka9LmZD4Tn7VW1Yb3Cd5Ef6GhOIi2KlMn";

#[test]
fn a_log_does_not_forgive_what_ocr_gets_wrong() {
    let line = format!("pasted {OCR_TOKEN} and root@203.0.113.42 and roote203.0.113.42");
    let log = Redactor::new(Source::Log).with_kinds(&Kind::all());
    assert_eq!(
        log.line(&line),
        line.replace("root@203.0.113.42", "root@[hidden]")
    );
    let screen = Redactor::new(Source::Screen).line(&line);
    assert_eq!(
        screen,
        "pasted [hidden] and root@[hidden] and roote[hidden]"
    );
}

#[test]
fn a_log_hides_credentials_only_unless_asked() {
    let line = "mail a@b.example from 203.0.113.42 card 4111 1111 1111 1111";
    assert_eq!(Redactor::new(Source::Log).line(line), line);
    let more = Redactor::new(Source::Log).with_kinds(&[Kind::Email, Kind::Card, Kind::Address]);
    assert_eq!(more.line(line), "mail [hidden] from [hidden] card [hidden]");
}

#[test]
fn a_log_shows_the_label_and_a_screen_hides_it() {
    let line = "ghp_R8x2Kq9LmZp4Tn7Vw1Yb3Cd5Ef6Gh0Ij2KlMn";
    assert_eq!(Redactor::new(Source::Log).line(line), "ghp_[hidden]");
    assert_eq!(Redactor::new(Source::Screen).line(line), "[hidden]");
    let found = Redactor::new(Source::Log).find(line);
    assert_eq!(
        found,
        [Found {
            range: 4..line.len(),
            kind: Kind::Key
        }]
    );
}

#[test]
fn only_a_log_is_cleaned_of_escapes() {
    let line = "\x1b[31mred\x1b[0m";
    assert_eq!(Redactor::new(Source::Log).line(line), "red");
    assert_eq!(Redactor::new(Source::Screen).line(line), line);
}

#[test]
fn the_replacement_can_be_chosen() {
    let redactor = Redactor::new(Source::Log).with_replacement("***");
    assert_eq!(redactor.line("password=hunter2"), "password=***");
}

#[test]
fn literals_are_hidden_but_short_ones_are_not() {
    let redactor = Redactor::new(Source::Log)
        .with_literals(["  long-enough-secret ".to_owned(), "short".to_owned()]);
    assert_eq!(
        redactor.line("a long-enough-secret and short"),
        "a [hidden] and short"
    );
    let found = redactor.find("long-enough-secret");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].kind, Kind::Key);
}

#[test]
fn hiding_a_line_twice_changes_nothing() {
    let log = Redactor::new(Source::Log);
    let screen = Redactor::new(Source::Screen);
    for line in [
        "password=hunter2 next",
        "Cookie: a=b; c=d",
        "Authorization: Bearer abcdefgh123",
        "cloning https://matus:s3cret@git.example/x.git",
        "key sk_live_51Habcdefgh",
        "blob 3q2+7wABAgMEBQYHCAkKCwwNDg8QERITFBUWFxgZGhscHR4f done",
    ] {
        let once = log.line(line);
        assert_eq!(log.line(&once), once, "{line}");
        let once = screen.line(line);
        assert_eq!(screen.line(&once), once, "{line}");
    }
}

#[test]
fn every_kind_has_words_and_a_place_in_the_list() {
    for kind in Kind::all() {
        assert!(!kind.singular().is_empty() && !kind.plural().is_empty());
    }
    assert_eq!(Kind::all().len(), 11);
    assert_eq!(Kind::Email.plural(), "emails");
    assert_eq!(Kind::Cookie.singular(), "cookie");
}

#[test]
fn a_secret_cut_at_a_multibyte_character_does_not_panic() {
    let line = format!("password: {}", "é".repeat(200));
    let hidden = Redactor::new(Source::Screen).line(&line);
    assert!(hidden.starts_with("password: [hidden]"));
}
