//! What the screen's patterns find in what OCR read: people and payments.

use losos_redact::{Kind, Redactor, Source};

/// The secrets found, as text, with kinds.
fn found(text: &str) -> Vec<(&str, Kind)> {
    Redactor::new(Source::Screen)
        .find(text)
        .into_iter()
        .map(|f| (&text[f.range], f.kind))
        .collect()
}

#[test]
fn emails() {
    assert_eq!(
        found("Signed in as matus.example@proton.me"),
        [("matus.example@proton.me", Kind::Email)]
    );
}

#[test]
fn labelled_values_run_to_the_end_of_the_line() {
    assert_eq!(
        found("Password: hunter2-Correct-Horse"),
        [("hunter2-Correct-Horse", Kind::Password)]
    );
    assert_eq!(found("pin=1234"), [("1234", Kind::Password)]);
    // OCR's reading of `GITHUB_TOKEN=ghp_…`, underscores gone.
    assert_eq!(
        found("export GITHUB TOKEN=ghp R8x2Ka9LmZD4Tn7VW1Yb3Cd5Ef6GhOIi2KlMn"),
        [("ghp R8x2Ka9LmZD4Tn7VW1Yb3Cd5Ef6GhOIi2KlMn", Kind::Key)]
    );
    assert_eq!(
        found("IBAN: SK31 1200 0000 1987 4263 7541"),
        [("SK31 1200 0000 1987 4263 7541", Kind::Iban)]
    );
}

#[test]
fn words_that_merely_contain_a_label_are_not_labels() {
    assert_eq!(found("Compass: north"), Vec::new());
    assert_eq!(found("Spinning: yes"), Vec::new());
    assert_eq!(found("Passed: 12, Pinned: 3, Author: Matus"), Vec::new());
}

#[test]
fn a_label_gives_the_kind_not_the_value() {
    // The value says "token" and "key"; the label says password.
    assert_eq!(
        found("Password: token-key"),
        [("token-key", Kind::Password)]
    );
}

#[test]
fn card_numbers() {
    assert_eq!(
        found("Card 4111 1111 1111 1111 exp 09/29"),
        [("4111 1111 1111 1111", Kind::Card)]
    );
    assert_eq!(
        found("4111111111111111"),
        [("4111111111111111", Kind::Card)]
    );
    // Not Luhn and not grouped like a card: an order number.
    assert_eq!(found("Order 1234567890123"), Vec::new());
}

#[test]
fn ibans_are_checked() {
    assert_eq!(
        found("pay to SK31 1200 0000 1987 4263 7541 today"),
        [("SK31 1200 0000 1987 4263 7541", Kind::Iban)]
    );
    assert_eq!(
        found("GB82WEST12345698765432"),
        [("GB82WEST12345698765432", Kind::Iban)]
    );
    assert_eq!(found("GB00WEST12345698765432"), Vec::new());
}

#[test]
fn phones_in_international_form() {
    assert_eq!(
        found("Phone: +421 905 123 456"),
        [("+421 905 123 456", Kind::Phone)]
    );
    assert_eq!(found("+1 2"), Vec::new());
}

#[test]
fn public_addresses_only() {
    assert_eq!(
        found("ssh roote203.0.113.42 -p 22"),
        [("203.0.113.42", Kind::Address)]
    );
    assert_eq!(
        found("gateway 192.168.1.1, dns 10.0.0.53, lo 127.0.0.1"),
        Vec::new()
    );
    assert_eq!(
        found("addr 2001:db8:85a3::8a2e:370:7334/64"),
        [("2001:db8:85a3::8a2e:370:7334", Kind::Address)]
    );
    assert_eq!(found("at 12:30:45 on 2026-10-29"), Vec::new());
}

#[test]
fn a_screen_line_is_rewritten_with_the_replacement() {
    let redactor = Redactor::new(Source::Screen);
    assert_eq!(
        redactor.line("mail a@b.example, Password: hunter2"),
        "mail [hidden], Password: [hidden]"
    );
}
