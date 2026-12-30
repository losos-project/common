use std::fs;
use std::path::PathBuf;

/// A directory standing in for `/`: every check is rooted.
///
/// No check opens an absolute path, so tests build a fake `/sys` and
/// `/proc` and pass it to [`Root::new`]. [`Root::live`] is the machine.
#[derive(Clone, Debug)]
pub struct Root {
    base: PathBuf,
    copies: Option<String>,
}

impl Root {
    /// A tree rooted at `base`.
    #[must_use]
    pub fn new(base: impl Into<PathBuf>) -> Self {
        Self {
            base: base.into(),
            copies: None,
        }
    }

    /// The running machine, rooted at `/`.
    #[must_use]
    pub fn live() -> Self {
        Self::new("/")
    }

    /// Read a sysctl this process may not from its copy in `folder`.
    ///
    /// Some, such as `net.core.bpf_jit_harden`, take a capability that a
    /// sandboxed service gives up. What starts it leaves the value in a file
    /// named after the knob. `folder` is rooted like every other path.
    #[must_use]
    pub fn with_copies(mut self, folder: impl Into<String>) -> Self {
        self.copies = Some(folder.into());
        self
    }

    /// The copy left of a sysctl, written with dots.
    pub(crate) fn copy(&self, knob: &str) -> Option<String> {
        self.read(&format!("{}/{knob}", self.copies.as_ref()?))
    }

    /// Resolve an absolute system path against this root.
    fn resolve(&self, absolute: &str) -> PathBuf {
        self.base.join(absolute.trim_start_matches('/'))
    }

    /// The file's text, trimmed, or none when it cannot be read.
    pub(crate) fn read(&self, absolute: &str) -> Option<String> {
        fs::read_to_string(self.resolve(absolute))
            .ok()
            .map(|text| text.trim().to_string())
    }

    /// The file's raw bytes, for binary files such as efivars.
    pub(crate) fn read_bytes(&self, absolute: &str) -> Option<Vec<u8>> {
        fs::read(self.resolve(absolute)).ok()
    }

    pub(crate) fn exists(&self, absolute: &str) -> bool {
        self.resolve(absolute).exists()
    }

    /// Entry names of a directory, sorted, empty when it does not exist.
    pub(crate) fn entries(&self, absolute: &str) -> Vec<String> {
        let mut found: Vec<String> = fs::read_dir(self.resolve(absolute))
            .map(|dir| {
                dir.filter_map(Result::ok)
                    .map(|entry| entry.file_name().to_string_lossy().into_owned())
                    .collect()
            })
            .unwrap_or_default();
        found.sort();
        found
    }
}
