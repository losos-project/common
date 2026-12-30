//! Every machine on this computer, and what can be done with them.

mod acting;

use std::{collections::BTreeSet, io::ErrorKind, sync::OnceLock};

use losos_libvirt::{Connection, Domain, ErrorCode};

use crate::{Error, Keeper, Kept, Machine, Record, Result};

/// Every machine on this computer.
#[derive(Debug)]
pub struct Machines {
    libvirt: Option<Connection>,
    record: Record,
    kept: Kept,
    keeper: OnceLock<Keeper>,
}

impl Machines {
    /// To look at the machines, which every account may.
    ///
    /// # Errors
    /// libvirt does not answer.
    pub fn look() -> Result<Machines> {
        Machines::of(true)
    }

    /// To start, stop and change them too, which libvirt lets root and
    /// administrators do.
    ///
    /// # Errors
    /// libvirt does not answer, or refuses.
    pub fn manage() -> Result<Machines> {
        Machines::of(false)
    }

    fn of(read_only: bool) -> Result<Machines> {
        let libvirt = match Connection::open(read_only) {
            // systemd makes its socket as the computer starts, whether the
            // daemon runs or not: without one, libvirt is not installed.
            Err(losos_libvirt::Error::Io(error)) if error.kind() == ErrorKind::NotFound => None,
            open => Some(open?),
        };
        Ok(Machines::with(libvirt, Record::default(), Kept::default()))
    }

    /// The machines of this connection, where there is a libvirt, and of
    /// these records and definitions.
    #[must_use]
    pub fn with(libvirt: Option<Connection>, record: Record, kept: Kept) -> Machines {
        Machines {
            libvirt,
            record,
            kept,
            keeper: OnceLock::new(),
        }
    }

    /// The running machine at vsock address `cid`: the one a connection came
    /// from, as the kernel stamps each with its sender's address.
    ///
    /// # Errors
    /// It cannot be said for sure which machine that is; refuse the caller.
    pub fn at(&self, cid: u32) -> Result<Option<Machine>> {
        let mut found = None;
        for machine in self.running()? {
            if machine.cid == Some(cid) && found.replace(machine).is_some() {
                return Err(Error::Ambiguous(cid));
            }
        }
        Ok(found)
    }

    /// The machines that run.
    ///
    /// # Errors
    /// What runs them cannot be asked, or a definition is not readable.
    pub fn running(&self) -> Result<Vec<Machine>> {
        self.definitions()?
            .iter()
            .map(|definition| Machine::read(definition, true))
            .collect()
    }

    /// The definitions of the machines that run, for what [`Machine`] does
    /// not say of them.
    ///
    /// # Errors
    /// What runs them cannot be asked.
    pub fn definitions(&self) -> Result<Vec<String>> {
        let mut definitions = self.record.definitions()?;
        for domain in self.domains()? {
            if domain.id >= 0 {
                definitions.extend(self.definition(&domain)?);
            }
        }
        Ok(definitions)
    }

    /// Every machine there is, running or not.
    ///
    /// # Errors
    /// What runs them cannot be asked, or a definition is not readable.
    pub fn all(&self) -> Result<Vec<Machine>> {
        self.listed()?
            .iter()
            .map(|(definition, running)| Machine::read(definition, *running))
            .collect()
    }

    /// The definition of every machine there is, and whether it runs, for what
    /// [`Machine`] does not say of them. The keeper's own go before libvirt's
    /// of the same name, which are what it took over.
    ///
    /// # Errors
    /// What runs them cannot be asked.
    pub fn listed(&self) -> Result<Vec<(String, bool)>> {
        let mut listed = Vec::new();
        let mut known = BTreeSet::new();
        for (name, definition) in self.record.named()? {
            known.insert(name);
            listed.push((definition, true));
        }
        for name in self.kept.names()? {
            if known.insert(name.clone())
                && let Some(definition) = self.kept.definition(&name)?
            {
                listed.push((definition, false));
            }
        }
        for domain in self.domains()? {
            if !known.contains(&domain.name)
                && let Some(definition) = self.definition(&domain)?
            {
                listed.push((definition, domain.id >= 0));
            }
        }
        Ok(listed)
    }

    /// The machine called `name`, if there is one.
    ///
    /// # Errors
    /// What runs the machines cannot be asked, or a definition is not
    /// readable.
    pub fn named(&self, name: &str) -> Result<Option<Machine>> {
        Ok(self.all()?.into_iter().find(|machine| machine.name == name))
    }

    fn domains(&self) -> Result<Vec<Domain>> {
        Ok(match &self.libvirt {
            Some(libvirt) => libvirt.list_all_domains()?,
            None => Vec::new(),
        })
    }

    /// The definition of `domain`, unless libvirt has forgotten it since.
    fn definition(&self, domain: &Domain) -> Result<Option<String>> {
        let Some(libvirt) = &self.libvirt else {
            return Ok(None);
        };
        match libvirt.domain_xml(domain) {
            Err(error) if error.is(ErrorCode::NoDomain) => Ok(None),
            definition => Ok(Some(definition?)),
        }
    }
}
