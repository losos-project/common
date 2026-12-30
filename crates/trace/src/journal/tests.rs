//! Which streams are the journal.

use super::*;

#[test]
fn only_the_named_stream_is_the_journal() {
    let manifest = File::open("Cargo.toml").unwrap();
    let other = File::open("src/lib.rs").unwrap();
    let found = manifest.metadata().unwrap();
    let journal = Journal(format!("{}:{}", found.dev(), found.ino()));
    assert!(journal.is(&manifest));
    assert!(!journal.is(&other));
}

#[test]
fn a_malformed_name_is_no_stream() {
    let file = File::open("Cargo.toml").unwrap();
    assert!(!Journal(String::new()).is(&file));
    assert!(!Journal("journal".to_string()).is(&file));
}
