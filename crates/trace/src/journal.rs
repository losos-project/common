//! Whether a program's stderr goes straight to the journal.

use std::fs::File;
use std::io;
use std::os::fd::AsFd;
use std::os::unix::fs::MetadataExt;

/// The journal stream systemd names in `JOURNAL_STREAM`, as `device:inode`.
///
/// A service's children inherit the variable, also those whose stderr the
/// service reads through a pipe. Only a stderr that is this very stream is
/// read by journald; anyone else would see the `<N>` prefix as text.
pub(crate) struct Journal(String);

impl Journal {
    /// The stream this program was started with, if any.
    pub(crate) fn named() -> Option<Self> {
        std::env::var("JOURNAL_STREAM").ok().map(Self)
    }

    /// Whether this program's stderr is the stream.
    pub(crate) fn is_stderr(&self) -> bool {
        io::stderr()
            .as_fd()
            .try_clone_to_owned()
            .is_ok_and(|stderr| self.is(&File::from(stderr)))
    }

    fn is(&self, file: &File) -> bool {
        file.metadata()
            .is_ok_and(|found| self.0 == format!("{}:{}", found.dev(), found.ino()))
    }
}

#[cfg(test)]
mod tests {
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
}
