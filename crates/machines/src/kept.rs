//! The machines that `LosOS` Desktop's keeper has, running or not.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use crate::{Error, Result};

/// Where the keeper (`losos-machine-keeper`) has the definitions of its
/// machines: a folder for each, which every account reads and only root
/// writes. A computer without a keeper has no such folder, and no machine in
/// it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Kept {
    folder: PathBuf,
}

impl Default for Kept {
    fn default() -> Kept {
        Kept::under(Path::new("/var/lib/losos-machine-definitions"))
    }
}

impl Kept {
    /// The definitions in `folder`.
    #[must_use]
    pub fn under(folder: &Path) -> Kept {
        Kept {
            folder: folder.to_owned(),
        }
    }

    /// The names of its machines.
    ///
    /// # Errors
    /// The folder is not readable.
    pub fn names(&self) -> Result<Vec<String>> {
        let entries = match fs::read_dir(&self.folder) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            entries => entries.map_err(Error::Records)?,
        };
        let mut names = Vec::new();
        for entry in entries {
            let entry = entry.map_err(Error::Records)?;
            if let Some(name) = entry.file_name().to_str()
                && self.has(name)
            {
                names.push(name.to_owned());
            }
        }
        names.sort();
        Ok(names)
    }

    /// Whether the machine `name` is one of its.
    #[must_use]
    pub fn has(&self, name: &str) -> bool {
        self.file(name).is_some_and(|file| file.is_file())
    }

    /// The definition of its machine `name`, if there is one.
    ///
    /// # Errors
    /// It is not readable.
    pub fn definition(&self, name: &str) -> Result<Option<String>> {
        let Some(file) = self.file(name) else {
            return Ok(None);
        };
        match fs::read_to_string(file) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            definition => definition.map(Some).map_err(Error::Records),
        }
    }

    /// The file of the machine `name`, when a machine can be called that.
    fn file(&self, name: &str) -> Option<PathBuf> {
        let usable = !name.is_empty() && !name.starts_with('.') && !name.contains('/');
        usable.then(|| self.folder.join(name).join("machine.xml"))
    }
}
