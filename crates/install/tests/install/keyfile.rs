//! The key file: hex, the right length, private, and never replaced.

use std::os::unix::fs::PermissionsExt;

use losos_install_core::Keyfile;

#[test]
fn the_text_is_hex_with_no_nul_and_no_newline() {
    let random: Vec<u8> = (0..=255).cycle().take(Keyfile::Random.count()).collect();
    let text = Keyfile::text(&random);
    assert_eq!(text.len(), Keyfile::Chars.count());
    assert!(text.starts_with("000102"));
    assert!(!text.contains('\0') && !text.contains('\n'));
    assert!(Keyfile::is_valid(text.as_bytes()));
}

#[test]
fn raw_bytes_or_a_trailing_newline_are_not_a_key_file() {
    let mut text = Keyfile::text(&[0; 2048]).into_bytes();
    assert!(Keyfile::is_valid(&text));
    text.push(b'\n');
    assert!(!Keyfile::is_valid(&text));
    assert!(!Keyfile::is_valid(&[0; 4096]));
}

#[test]
fn create_writes_a_private_file_once() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("keys/persist-keyfile");
    let mut zeros = std::io::repeat(7);
    assert!(Keyfile::create(&path, &mut zeros).unwrap());
    let text = std::fs::read(&path).unwrap();
    assert!(Keyfile::is_valid(&text));
    let mode = |p: &std::path::Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode(&path), 0o600);
    assert_eq!(mode(path.parent().unwrap()), 0o700);
    // A second run keeps the key the first run formatted with.
    let mut other = std::io::repeat(9);
    assert!(!Keyfile::create(&path, &mut other).unwrap());
    assert_eq!(std::fs::read(&path).unwrap(), text);
}

#[test]
fn a_short_random_source_fails_and_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("k");
    let mut short: &[u8] = &[1, 2, 3];
    assert!(Keyfile::create(&path, &mut short).is_err());
    assert!(!path.exists());
}
