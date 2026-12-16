//! The store's bookkeeping, over a fake seal and a counting random source.

use std::path::PathBuf;
use std::sync::Arc;

use crate::{CountingEntropy, Credentials, FakeSeal, Format, Key, Limit, Refused, Source, Status};

fn fixture() -> (tempfile::TempDir, Credentials, Arc<FakeSeal>) {
    let dir = tempfile::tempdir().unwrap();
    let store = dir.path().join("credstore.encrypted");
    let run = dir.path().join("run");
    std::fs::create_dir_all(&store).unwrap();
    std::fs::create_dir_all(run.join("adopted")).unwrap();
    let registry = serde_json::json!({
        "store": store,
        "runtimeDir": run,
        "key": "host",
        "entries": [
            {
                "name": "authelia-session",
                "app": "login",
                "description": "Encrypts the sessions of LosOS Login.",
                "format": "hex-64",
                "services": ["authelia-losos"],
                "restart": [],
                "rotate": true,
                "pane": null
            },
            {
                "name": "authelia-storage",
                "app": "login",
                "description": "Encrypts what LosOS Login stores.",
                "format": "hex-64",
                "services": ["authelia-losos"],
                "rotate": false
            },
            {
                "name": "backup-bucket",
                "app": "backup",
                "description": "The bucket's keys.",
                "format": null,
                "pane": "/settings/backup"
            }
        ]
    });
    let path = dir.path().join("credentials.json");
    std::fs::write(&path, registry.to_string()).unwrap();
    std::fs::write(store.join("authelia-session"), b"old").unwrap();
    std::fs::write(run.join("adopted/authelia-session"), b"").unwrap();
    let fake = Arc::new(FakeSeal::default());
    let creds = Credentials::new(
        path,
        Box::new(fake.clone()),
        Box::new(CountingEntropy::default()),
    );
    (dir, creds, fake)
}

#[test]
fn the_list_says_everything_but_the_value() {
    let (_dir, creds, _) = fixture();
    let list = creds.list().unwrap();
    assert_eq!(list.len(), 3);
    assert!(list[0].set);
    assert!(list[0].notes.adopted);
    assert_eq!(list[0].source, Source::Box);
    assert_eq!(list[0].sealed_with, Key::Host);
    assert!(!list[1].set);
    assert_eq!(list[2].source, Source::Owner);
    assert!(!list[2].rotate, "a value a person gives is never made here");
    let text = serde_json::to_string(&list).unwrap();
    assert!(text.contains(r#""source":"box""#), "{text}");
    assert!(
        text.contains(r#""pane":null,"remade":false,"adopted":true"#),
        "{text}"
    );
    assert!(!text.contains("old"), "the sealed bytes leaked: {text}");
}

#[test]
fn a_new_value_is_sealed_under_its_name_and_its_readers_restart() {
    let (_dir, creds, fake) = fixture();
    let row = creds.rotate("authelia-session").unwrap().unwrap();
    assert!(!row.notes.adopted, "the note about the old value is gone");
    let value = creds.get("authelia-session").unwrap().unwrap();
    assert_eq!(value.len(), 128);
    assert!(value.iter().all(u8::is_ascii_hexdigit));
    assert_eq!(*fake.restarted.lock().unwrap(), vec!["authelia-losos"]);
    assert!(creds.rotate("authelia-session").unwrap().unwrap().set);
    assert_ne!(creds.get("authelia-session").unwrap().unwrap(), value);
}

#[test]
fn some_credentials_cannot_be_replaced_from_here() {
    let (_dir, creds, fake) = fixture();
    let refused = |name| creds.rotate(name).unwrap().unwrap_err();
    assert_eq!(refused("authelia-storage"), Refused::NotRotatable);
    assert_eq!(refused("backup-bucket"), Refused::NotRotatable);
    assert_eq!(refused("nope"), Refused::NotFound);
    assert_eq!(*fake.restarted.lock().unwrap(), Vec::<String>::new());
}

#[test]
fn a_value_a_person_gives_round_trips_and_goes() {
    let (_dir, creds, _) = fixture();
    assert_eq!(creds.get("backup-bucket").unwrap(), None);
    let env = b"AWS_SECRET_ACCESS_KEY=s\n";
    creds.put("backup-bucket", env).unwrap().unwrap();
    assert_eq!(creds.get("backup-bucket").unwrap().unwrap(), env);
    let large = vec![b'a'; Limit::Value.bytes() + 1];
    assert_eq!(
        creds.put("backup-bucket", &large).unwrap(),
        Err(Refused::TooLarge)
    );
    creds.remove("backup-bucket").unwrap();
    assert_eq!(creds.get("backup-bucket").unwrap(), None);
    assert!(creds.get("not-ours").is_err());
}

#[test]
fn the_shapes() {
    let entropy = CountingEntropy::default();
    assert_eq!(Format::Hex32.make(&entropy).unwrap().len(), 64);
    assert_eq!(Format::Hex64.make(&entropy).unwrap().len(), 128);
    assert_eq!(Format::Base64of24.make(&entropy).unwrap().len(), 32);
    assert!(Format::Rsa2048.make(&entropy).is_err());
    let unit = crate::SystemdCreds::unit_name;
    assert_eq!(unit("authelia-losos"), "authelia-losos.service");
    assert_eq!(unit("k3s.service"), "k3s.service");
}

#[test]
fn the_key_the_boot_unit_used_wins() {
    let (dir, creds, _) = fixture();
    assert_eq!(creds.key().unwrap(), Some(Key::Host));
    std::fs::write(dir.path().join("run/key"), "tpm2\n").unwrap();
    assert_eq!(creds.key().unwrap(), Some(Key::Tpm2));
    assert_eq!(creds.list().unwrap()[0].sealed_with, Key::Tpm2);
}

#[test]
fn no_registry_is_an_empty_list() {
    let dir = tempfile::tempdir().unwrap();
    let creds = Credentials::new(
        dir.path().join("none.json"),
        Box::new(FakeSeal::default()),
        Box::new(CountingEntropy::default()),
    );
    assert_eq!(creds.list().unwrap(), Vec::<Status>::new());
    assert!(creds.rotate("x").is_err());
}

#[test]
fn an_older_plaintext_is_adopted_once_and_then_deleted() {
    let (dir, creds, _) = fixture();
    let link = dir.path().join("link");
    let empty = dir.path().join("empty");
    let plain = dir.path().join("bucket.env");
    std::fs::write(&empty, b"").unwrap();
    std::fs::write(&plain, b"KEY=v\n").unwrap();
    std::os::unix::fs::symlink(&plain, &link).unwrap();
    let legacy: Vec<PathBuf> = vec![link.clone(), empty.clone(), plain.clone()];
    let from = creds.adopt("backup-bucket", &legacy).unwrap();
    assert_eq!(
        from,
        Some(plain.clone()),
        "not the link, not the empty file"
    );
    assert_eq!(creds.get("backup-bucket").unwrap().unwrap(), b"KEY=v\n");
    assert!(creds.list().unwrap()[2].notes.adopted);
    assert!(!plain.exists() && !empty.exists(), "the plaintext is gone");
    assert!(
        std::fs::symlink_metadata(&link).is_ok(),
        "a link is left alone"
    );
    std::fs::write(&plain, b"KEY=other\n").unwrap();
    assert_eq!(creds.adopt("backup-bucket", &legacy).unwrap(), None);
    assert_eq!(creds.get("backup-bucket").unwrap().unwrap(), b"KEY=v\n");
    assert!(
        !plain.exists(),
        "a sealed copy retires a late plaintext too"
    );
}
