//! Machines that a systemd unit of their own runs, without libvirt.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use crate::{Error, Result};

/// Where such a unit records its machine while it runs: a file in a folder
/// only root writes, holding the machine's definition as libvirt would.
///
/// systemd puts it there before QEMU starts and takes it away after QEMU has
/// ended, so nothing has to be running to answer for these machines.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Record {
    folder: PathBuf,
}

impl Default for Record {
    fn default() -> Record {
        Record::under(Path::new("/run/losos-machines"))
    }
}

impl Record {
    /// The records in `folder`.
    #[must_use]
    pub fn under(folder: &Path) -> Record {
        Record {
            folder: folder.to_owned(),
        }
    }

    /// The definitions of the machines that run now. No folder means that
    /// no unit has run one since the computer started.
    ///
    /// # Errors
    /// The folder or a record in it is not readable.
    pub fn definitions(&self) -> Result<Vec<String>> {
        let named = self.named()?.into_iter();
        Ok(named.map(|(_, definition)| definition).collect())
    }

    /// The same, with each machine's name.
    pub(crate) fn named(&self) -> Result<Vec<(String, String)>> {
        let entries = match fs::read_dir(&self.folder) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            entries => entries.map_err(Error::Records)?,
        };
        let mut named = Vec::new();
        for entry in entries {
            let path = entry.map_err(Error::Records)?.path();
            if path.extension().is_none_or(|extension| extension != "xml") {
                continue;
            }
            match fs::read_to_string(&path) {
                Ok(definition) => {
                    let name = path.file_stem().unwrap_or_default();
                    named.push((name.to_string_lossy().into_owned(), definition));
                }
                // Its machine ended since the folder was listed.
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => return Err(Error::Records(error)),
            }
        }
        Ok(named)
    }
}
