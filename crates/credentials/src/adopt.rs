//! Taking over a value an older build kept as a plaintext file.

use std::io::Write;
use std::path::{Path, PathBuf};

use crate::{Credentials, Error, Note};

impl Credentials {
    /// Adopt `name` from the first of `legacy` that is a regular, non-empty
    /// file (not a link), when nothing is sealed yet; note it as adopted.
    /// Once a sealed copy is in place, every legacy file is overwritten
    /// once with random bytes and deleted. Returns the file adopted from.
    ///
    /// # Errors
    /// Without a store, for a name not in it, or when a step fails.
    pub fn adopt(&self, name: &str, legacy: &[PathBuf]) -> Result<Option<PathBuf>, Error> {
        let reg = self.require()?;
        if reg.entry(name).is_none() {
            return Err(Error::Unknown(name.to_string()));
        }
        let sealed = reg.sealed(name);
        let mut from = None;
        if !sealed.exists()
            && let Some(path) = legacy.iter().find(|p| Credentials::plain(p))
        {
            let value = std::fs::read(path).map_err(Error::io(format!("reading {name}")))?;
            self.seal
                .seal(name, reg.key, &value, &sealed)
                .map_err(Error::io(format!("sealing {name}")))?;
            let note = reg.note(Note::Adopted, name);
            if let Some(dir) = note.parent() {
                std::fs::create_dir_all(dir).map_err(Error::io("making the notes"))?;
            }
            std::fs::write(&note, b"").map_err(Error::io("noting the adoption"))?;
            from = Some(path.clone());
        }
        if sealed.exists() {
            for path in legacy.iter().filter(|p| Credentials::regular(p)) {
                self.retire(path)?;
            }
        }
        Ok(from)
    }

    /// A regular, non-empty file that is not a link.
    fn plain(path: &Path) -> bool {
        Credentials::regular(path) && std::fs::metadata(path).is_ok_and(|m| m.len() > 0)
    }

    /// A regular file that is not a link.
    fn regular(path: &Path) -> bool {
        std::fs::symlink_metadata(path).is_ok_and(|m| m.is_file())
    }

    /// One overwrite with random bytes, then delete. Best effort and no
    /// more: ext4 journals metadata and may put the new block elsewhere.
    fn retire(&self, path: &Path) -> Result<(), Error> {
        let size = std::fs::metadata(path).map_or(0, |m| m.len());
        let mut noise = vec![0; usize::try_from(size).unwrap_or(0)];
        self.entropy
            .fill(&mut noise)
            .map_err(Error::io("the system random source failed"))?;
        if let Ok(mut file) = std::fs::OpenOptions::new().write(true).open(path) {
            let _ = file.write_all(&noise).and_then(|()| file.sync_all());
        }
        std::fs::remove_file(path).map_err(Error::io(format!("deleting {}", path.display())))
    }
}
