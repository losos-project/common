//! Tang arguments and the Clevis policy.

use losos_install_core::{ClevisPolicy, Refusal, Tang, Unlock};

const THP: &str = "x3ZDsT7uAzTcJiJ9qZ7f0wJ8Kq0pEJ2O5b5b7l7XyZk";

fn server(url: &str, required: bool) -> Tang {
    Tang {
        required,
        ..Tang::parse(&format!("{url}#{THP}")).unwrap()
    }
}

#[test]
fn an_argument_is_checked_like_the_option() {
    let t = Tang::parse(&format!("http://192.168.1.2:7500#{THP}")).unwrap();
    assert_eq!(
        (t.url.as_str(), t.required),
        ("http://192.168.1.2:7500", false)
    );
    for bad in [
        "http://h",
        "ftp://h#abcdefghijklmnopqrstuvwxyz",
        "http://#abcdefghijklmnopqrstuvwxyz",
    ] {
        assert!(
            matches!(Tang::parse(bad), Err(Refusal::BadTang(_))),
            "{bad}"
        );
    }
    assert!(Tang::parse(&format!("http://h\"x#{THP}")).is_err());
    assert!(Tang::parse("http://h#short").is_err());
}

#[test]
fn the_tpm2_and_any_one_optional_server() {
    let ClevisPolicy(p) =
        ClevisPolicy::new(&[server("http://a", false), server("http://b", false)]);
    let v: serde_json::Value = serde_json::from_str(&p).unwrap();
    assert_eq!(v["t"], 2);
    assert_eq!(v["pins"]["tpm2"], serde_json::json!({}));
    assert_eq!(v["pins"]["sss"]["t"], 1);
    assert_eq!(
        v["pins"]["sss"]["pins"]["tang"].as_array().unwrap().len(),
        2
    );
    assert!(v["pins"].get("tang").is_none());
}

#[test]
fn a_required_server_is_a_pin_of_its_own() {
    let ClevisPolicy(p) =
        ClevisPolicy::new(&[server("http://home", false), server("https://edge", true)]);
    let v: serde_json::Value = serde_json::from_str(&p).unwrap();
    assert_eq!(v["t"], 3);
    assert_eq!(v["pins"]["tang"][0]["url"], "https://edge");
    assert_eq!(v["pins"]["sss"]["pins"]["tang"][0]["url"], "http://home");
    let ClevisPolicy(alone) = ClevisPolicy::new(&[server("https://edge", true)]);
    let v: serde_json::Value = serde_json::from_str(&alone).unwrap();
    assert_eq!(v["t"], 2);
    assert!(v["pins"].get("sss").is_none());
}

#[test]
fn clevis_needs_a_server_and_at_most_one_required() {
    assert_eq!(Unlock::Clevis(Vec::new()).policy(), Err(Refusal::NoTang));
    let two = Unlock::Clevis(vec![server("https://a", true), server("https://b", true)]);
    assert_eq!(two.policy(), Err(Refusal::SeveralRequired));
    assert_eq!(Unlock::Tpm.policy(), Ok(None));
}

#[test]
fn the_chip_is_the_default_where_there_is_one_and_forcing_it_without_one_is_refused() {
    assert_eq!(Unlock::resolve(None, true), Ok(Unlock::Tpm));
    assert_eq!(Unlock::resolve(None, false), Ok(Unlock::Keyfile));
    assert_eq!(Unlock::resolve(Some(false), true), Ok(Unlock::Keyfile));
    assert_eq!(Unlock::resolve(Some(true), false), Err(Refusal::NoChip));
}
