//! The last line of a job's log: blanks skipped, capped, and only the end
//! of a long file read.

use losos_unit_watch::{LogBound, Tail};

#[test]
fn the_last_line_skips_blanks_and_trims() {
    let lines = ["first", "  ", "  last line  ", ""].map(String::from);
    assert_eq!(Tail::last_line(&lines), "last line");
    assert_eq!(Tail::last_line(&[]), "");
    assert_eq!(Tail::last_line(&[String::new(), "   ".into()]), "");
}

#[test]
fn the_last_line_is_capped() {
    let cap = usize::try_from(LogBound::LineChars.value()).unwrap();
    assert_eq!(Tail::last_line(&["x".repeat(500)]).chars().count(), cap);
}

#[test]
fn a_log_that_does_not_read_is_no_line() {
    let dir = tempdir();
    assert_eq!(Tail::of_file(&dir.join("absent.log")), "");
    std::fs::create_dir(dir.join("blocked.log")).unwrap();
    assert_eq!(Tail::of_file(&dir.join("blocked.log")), "");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn only_the_window_at_the_end_is_read() {
    let dir = tempdir();
    let path = dir.join("job.log");
    let window = usize::try_from(LogBound::WindowBytes.value()).unwrap();
    // The window starts in the middle of a two-byte character: only the
    // first line read is spoiled, and the last one is whole.
    let body = format!("early\n{}\nlast line é\n", "é".repeat(window));
    std::fs::write(&path, body).unwrap();
    assert_eq!(Tail::of_file(&path), "last line é");
    std::fs::write(&path, "one\ntwo\n\n").unwrap();
    assert_eq!(Tail::of_file(&path), "two");
    std::fs::remove_dir_all(&dir).unwrap();
}

fn tempdir() -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "losos-unit-watch-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}
