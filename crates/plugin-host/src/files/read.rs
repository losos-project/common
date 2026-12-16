//! Reading under the roots.

use super::Files;
use crate::bound::Bound;
use crate::wit::Error;
use crate::wit::files::{Entry, Metadata};
use std::io::{Read, Seek, SeekFrom};
use std::os::unix::fs::MetadataExt;

impl Files<'_> {
    /// The whole file, at most [`Bound::MaxRead`] bytes.
    ///
    /// # Errors
    /// Denied, not found, or larger than the bound.
    pub fn read(&self, path: &str) -> Result<Vec<u8>, Error> {
        let a = self.resolve(path, false)?;
        let mut options = std::fs::OpenOptions::new();
        let mut f = Files::open_nofollow(&a.path, options.read(true))
            .map_err(|e| Files::io_error(&e, path))?;
        let max = Bound::MaxRead.bytes_u64();
        let mut out = Vec::new();
        f.by_ref()
            .take(max + 1)
            .read_to_end(&mut out)
            .map_err(|e| Files::io_error(&e, path))?;
        if u64::try_from(out.len()).unwrap_or(u64::MAX) > max {
            return Err(Error::Failed(format!("{path} is larger than {max} bytes")));
        }
        Ok(out)
    }

    /// At most `max` bytes from the end of the file.
    ///
    /// # Errors
    /// Denied, or not found.
    pub fn read_tail(&self, path: &str, max: u32) -> Result<Vec<u8>, Error> {
        let a = self.resolve(path, false)?;
        let mut options = std::fs::OpenOptions::new();
        let mut f = Files::open_nofollow(&a.path, options.read(true))
            .map_err(|e| Files::io_error(&e, path))?;
        let size = f.metadata().map_err(|e| Files::io_error(&e, path))?.len();
        let max = u64::from(max).min(Bound::MaxRead.bytes_u64());
        if size > max {
            f.seek(SeekFrom::Start(size - max))
                .map_err(|e| Files::io_error(&e, path))?;
        }
        let mut out = Vec::new();
        f.take(max)
            .read_to_end(&mut out)
            .map_err(|e| Files::io_error(&e, path))?;
        Ok(out)
    }

    /// The entries of a directory, by name.
    ///
    /// # Errors
    /// Denied, or not found.
    pub fn read_dir(&self, dir: &str) -> Result<Vec<Entry>, Error> {
        let a = self.resolve(dir, false)?;
        let mut out = Vec::new();
        for entry in std::fs::read_dir(&a.path).map_err(|e| Files::io_error(&e, dir))? {
            let entry = entry.map_err(|e| Files::io_error(&e, dir))?;
            let kind = entry
                .file_type()
                .map(Files::kind_of)
                .map_err(|e| Files::io_error(&e, dir))?;
            out.push(Entry {
                name: entry.file_name().to_string_lossy().into_owned(),
                kind,
            });
        }
        out.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(out)
    }

    /// What is at `path`, without following a final symlink.
    ///
    /// # Errors
    /// Denied, or not found.
    pub fn stat(&self, path: &str) -> Result<Metadata, Error> {
        let a = self.resolve(path, false)?;
        let m = std::fs::symlink_metadata(&a.path).map_err(|e| Files::io_error(&e, path))?;
        Ok(Metadata {
            kind: Files::kind_of(m.file_type()),
            size: m.len(),
            mode: m.mode() & 0o7777,
            uid: m.uid(),
            gid: m.gid(),
            modified: u64::try_from(m.mtime()).unwrap_or(0),
        })
    }
}
