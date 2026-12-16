//! What the screen's patterns find in what OCR read: credentials and wallets.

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
fn keys() {
    // Made-up keys, each split in two so that secret scanners reading this
    // file don't take them for real ones.
    for key in [
        concat!("gh", "p_R8x2Kq9LmZp4Tn7Vw1Yb3Cd5Ef6Gh0Ij2KlMn"),
        concat!("sk", "-ant-api03-Xk2Lm9Pq7Rs4Tu1Vw8Yz3Ab6Cd"),
        concat!("AK", "IAIOSFODNN7EXAMPLE"),
        concat!("AI", "zaSyD-9tSrke72PouQMnMX-a7eZSW0jkFMBWY"),
        concat!("xo", "xb-1234567890-abcdefghijklmnop"),
        "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.dozjgNryP4J3jVmNHl0w5N_XgL0n3I9PlFUP0THsR8U",
        "b3BlbnNzaC1rZXktdjEAAAAABG5vbmUAAAAEbm9uZQAAAAAAAAABAAAAMwAAAAtzc2gtZW",
    ] {
        assert_eq!(found(key), [(key, Kind::Key)], "{key}");
    }
}

#[test]
fn unreadable_key_bodies() {
    let body = "b3??bnNzaC1rZXk?d?EAAAAABG5vbmU?????bm9uZ0A???????AB???AMW?A??tzc2atZW";
    assert_eq!(found(body), [(body, Kind::Key)]);
}

#[test]
fn onions_even_misread() {
    for onion in [
        "duckduckgogg42xjoc72x3sjasowoarfbgcmvfimaftt6twagswzczad.onion",
        "duckduckgo42xjoc72x3sjasowoarfbgcmvfimaftt?twagswzczad.onion",
    ] {
        assert_eq!(found(onion), [(onion, Kind::Onion)]);
    }
}

#[test]
fn wallets() {
    assert_eq!(
        found("btc: bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq"),
        [("bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq", Kind::Wallet)]
    );
    // As OCR read it: `bcl…`, so only its randomness gives it away.
    assert_eq!(
        found("otc: bclgarosrrr7xfkvy5643lydnw9re59gtzzwf5mdq"),
        [("bclgarosrrr7xfkvy5643lydnw9re59gtzzwf5mdq", Kind::Key)]
    );
    assert_eq!(
        found("0x52908400098527886E0F7030069857D2E4169EE7"),
        [("0x52908400098527886E0F7030069857D2E4169EE7", Kind::Wallet)]
    );
}

#[test]
fn ordinary_text_is_left_alone() {
    for text in [
        "Weather today is sunny with light wind.",
        "build finished in 4.2s, 0 warnings",
        "Screenshot 2026-10-29 17-04.png",
        "/nix/store/0c9wbxfl3rq6vqh5lsh2ffimb8nbhq3j-derisk-0.1.0",
        "123e4567-e89b-12d3-a456-426614174000",
        "XDG_RUNTIME_DIR=/run/user/1000",
        "SomeLongIdentifierNameWithoutDigits",
        "HTTP2ConnectionManagerFactory",
        "/run/user/1000/derisk/screenshots/screen-12.png",
        "commit 3d018204a9eaf323cb96280846ffd62de5077d91",
        "derisk-redact v0.1.0 (crates/derisk-redact)",
        "version 1.2.3 released",
        "token rotation scheduled for tomorrow",
    ] {
        assert!(found(text).is_empty(), "{text}: {:?}", found(text));
    }
}

#[test]
fn overlapping_matches_merge() {
    // The label and the prefixed key both match the same value.
    let text = "token: ghp_R8x2Kq9LmZp4Tn7Vw1Yb3Cd5Ef6Gh0Ij2KlMn";
    assert_eq!(found(text).len(), 1);
}

#[test]
fn the_boxs_own_tokens_and_headers_are_found_on_a_screen_too() {
    let text = "url https://matus:s3cret@git.example/x.git";
    // The host makes it an email address too, and the longer span wins.
    assert_eq!(found(text), [("s3cret@git.example", Kind::Email)]);
    let text = "Cookie: sid=1; theme=dark";
    assert_eq!(found(text), [("sid=1; theme=dark", Kind::Cookie)]);
    let text = "used losos_pat_0123456789abcdef";
    assert_eq!(found(text), [("losos_pat_0123456789abcdef", Kind::Key)]);
}
