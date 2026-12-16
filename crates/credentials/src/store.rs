//! The store, read from the registry each time it is asked.

use std::path::PathBuf;

use crate::{Entropy, Error, Limit, Note, Refused, Registry, Seal, Status};

/// The store, over a registry file, a [`Seal`] and an [`Entropy`].
pub struct Credentials {
    pub(crate) registry: PathBuf,
    pub(crate) seal: Box<dyn Seal>,
    pub(crate) entropy: Box<dyn Entropy>,
}

impl Credentials {
    /// The store whose registry is the file at `registry`.
    #[must_use]
    pub fn new(registry: PathBuf, seal: Box<dyn Seal>, entropy: Box<dyn Entropy>) -> Self {
        Credentials {
            registry,
            seal,
            entropy,
        }
    }

    /// The registry as declared, or `None` on a build without one.
    ///
    /// # Errors
    /// When the file is there but does not read or parse.
    pub fn registry(&self) -> Result<Option<Registry>, Error> {
        Registry::read(&self.registry)
    }

    fn load(&self) -> Result<Option<Registry>, Error> {
        Ok(self.registry()?.map(Registry::with_used_key))
    }

    pub(crate) fn require(&self) -> Result<Registry, Error> {
        self.load()?.ok_or(Error::NoStore)
    }

    /// Every credential, in the registry's order; empty without a registry.
    ///
    /// # Errors
    /// When the registry does not read.
    pub fn list(&self) -> Result<Vec<Status>, Error> {
        let Some(reg) = self.load()? else {
            return Ok(Vec::new());
        };
        Ok(reg.entries.iter().map(|e| Status::of(&reg, e)).collect())
    }

    /// The key every credential here is sealed to.
    ///
    /// # Errors
    /// When the registry does not read.
    pub fn key(&self) -> Result<Option<crate::Key>, Error> {
        Ok(self.load()?.map(|r| r.key))
    }

    /// Make a new value for `name`, seal it and restart what reads it.
    ///
    /// # Errors
    /// Without a store, or when making, sealing or restarting fails.
    pub fn rotate(&self, name: &str) -> Result<Result<Status, Refused>, Error> {
        let reg = self.require()?;
        let Some(entry) = reg.entry(name) else {
            return Ok(Err(Refused::NotFound));
        };
        let (Some(format), true) = (entry.format, entry.rotate) else {
            return Ok(Err(Refused::NotRotatable));
        };
        let value = format.make(self.entropy.as_ref())?;
        self.seal
            .seal(&entry.name, reg.key, &value, &reg.sealed(&entry.name))
            .map_err(Error::io(format!("sealing {name}")))?;
        // The boot unit's notes describe the old value.
        for note in [Note::Remade, Note::Adopted] {
            let _ = std::fs::remove_file(reg.note(note, &entry.name));
        }
        let units = if entry.restart.is_empty() {
            &entry.services
        } else {
            &entry.restart
        };
        self.seal
            .restart(units)
            .map_err(Error::io(format!("restarting the readers of {name}")))?;
        Ok(Ok(Status::of(&reg, entry)))
    }

    /// Seal a value a person gave for `name`. The page that owns it checks
    /// its shape first; nothing reads it back out through a [`Status`].
    ///
    /// # Errors
    /// Without a store, or when sealing fails.
    pub fn put(&self, name: &str, value: &[u8]) -> Result<Result<(), Refused>, Error> {
        let reg = self.require()?;
        let Some(entry) = reg.entry(name) else {
            return Ok(Err(Refused::NotFound));
        };
        if value.len() > Limit::Value.bytes() {
            return Ok(Err(Refused::TooLarge));
        }
        self.seal
            .seal(&entry.name, reg.key, value, &reg.sealed(&entry.name))
            .map_err(Error::io(format!("sealing {name}")))?;
        Ok(Ok(()))
    }

    /// Open `name` for the caller's own use, `None` if it is not set.
    ///
    /// # Errors
    /// Without a store, for a name not in it, or when it does not open.
    pub fn get(&self, name: &str) -> Result<Option<Vec<u8>>, Error> {
        let reg = self.require()?;
        if reg.entry(name).is_none() {
            return Err(Error::Unknown(name.to_string()));
        }
        let path = reg.sealed(name);
        if !path.exists() {
            return Ok(None);
        }
        self.seal
            .open(name, &path)
            .map(Some)
            .map_err(Error::io(format!("opening {name}")))
    }

    /// Forget `name`: a person took the setting away.
    ///
    /// # Errors
    /// Without a store, for a name not in it, or when removing fails.
    pub fn remove(&self, name: &str) -> Result<(), Error> {
        let reg = self.require()?;
        if reg.entry(name).is_none() {
            return Err(Error::Unknown(name.to_string()));
        }
        match std::fs::remove_file(reg.sealed(name)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                Err(Error::Io(format!("removing {name}"), e))
            }
            _ => Ok(()),
        }
    }
}
