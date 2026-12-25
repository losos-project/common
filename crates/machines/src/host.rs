//! Every machine on this computer, and what can be done with them.

use std::net::IpAddr;

use losos_libvirt::{AddressSource, Affect, Connection, Domain, ErrorCode};

use crate::{Error, Machine, Record, Result};

/// Every machine on this computer.
#[derive(Debug)]
pub struct Machines {
    libvirt: Connection,
    record: Record,
}

impl Machines {
    /// To look at the machines, which every account may.
    ///
    /// # Errors
    /// libvirt does not answer.
    pub fn look() -> Result<Machines> {
        Ok(Machines::with(Connection::open(true)?, Record::default()))
    }

    /// To start, stop and change them too, which libvirt lets root and
    /// administrators do.
    ///
    /// # Errors
    /// libvirt does not answer, or refuses.
    pub fn manage() -> Result<Machines> {
        Ok(Machines::with(Connection::open(false)?, Record::default()))
    }

    /// The machines of this connection and these records.
    #[must_use]
    pub fn with(libvirt: Connection, record: Record) -> Machines {
        Machines { libvirt, record }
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
        for domain in self.libvirt.list_all_domains()? {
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
        let mut machines = Vec::new();
        for definition in self.record.definitions()? {
            machines.push(Machine::read(&definition, true)?);
        }
        for domain in self.libvirt.list_all_domains()? {
            if let Some(definition) = self.definition(&domain)? {
                machines.push(Machine::read(&definition, domain.id >= 0)?);
            }
        }
        Ok(machines)
    }

    /// The machine called `name`, if there is one.
    ///
    /// # Errors
    /// What runs the machines cannot be asked, or a definition is not
    /// readable.
    pub fn named(&self, name: &str) -> Result<Option<Machine>> {
        Ok(self.all()?.into_iter().find(|machine| machine.name == name))
    }

    /// Starts libvirt's machine `name`. One that runs already is left alone.
    ///
    /// # Errors
    /// There is no such machine, or libvirt could not start it.
    pub fn start(&self, name: &str) -> Result<()> {
        let domain = self.domain(name)?;
        if domain.id >= 0 {
            return Ok(());
        }
        Ok(self.libvirt.domain_create(&domain)?)
    }

    /// Starts a machine that libvirt forgets once it stops.
    ///
    /// # Errors
    /// libvirt could not start it.
    pub fn start_once(&self, definition: &str) -> Result<()> {
        self.libvirt.domain_create_xml(definition, &[])?;
        Ok(())
    }

    /// Stops libvirt's machine `name` at once, without asking it.
    ///
    /// # Errors
    /// There is no such machine, or libvirt could not stop it.
    pub fn stop_now(&self, name: &str) -> Result<()> {
        Ok(self.libvirt.domain_destroy(&self.domain(name)?)?)
    }

    /// Plugs `device`, as libvirt's XML describes one, into the running
    /// machine `name`.
    ///
    /// # Errors
    /// There is no such machine, or libvirt could not.
    pub fn plug(&self, name: &str, device: &str) -> Result<()> {
        let domain = self.domain(name)?;
        Ok(self.libvirt.attach_device(&domain, device, Affect::Live)?)
    }

    /// Unplugs it again. One that is gone already is no failure.
    ///
    /// # Errors
    /// There is no such machine, or libvirt could not.
    pub fn unplug(&self, name: &str, device: &str) -> Result<()> {
        let domain = self.domain(name)?;
        match self.libvirt.detach_device(&domain, device, Affect::Live) {
            Err(error) if error.is(ErrorCode::DeviceMissing) => Ok(()),
            done => Ok(done?),
        }
    }

    /// The addresses libvirt's DHCP gave the machine `name`.
    ///
    /// # Errors
    /// There is no such machine, or libvirt does not say.
    pub fn addresses(&self, name: &str) -> Result<Vec<IpAddr>> {
        let domain = self.domain(name)?;
        Ok(self
            .libvirt
            .domain_addresses(&domain, AddressSource::Lease)?)
    }

    fn domain(&self, name: &str) -> Result<Domain> {
        self.libvirt.lookup_domain_by_name(name).map_err(|error| {
            if error.is(ErrorCode::NoDomain) {
                Error::NoMachine(name.to_owned())
            } else {
                Error::Libvirt(error)
            }
        })
    }

    /// The definition of `domain`, unless libvirt has forgotten it since.
    fn definition(&self, domain: &Domain) -> Result<Option<String>> {
        match self.libvirt.domain_xml(domain) {
            Err(error) if error.is(ErrorCode::NoDomain) => Ok(None),
            definition => Ok(Some(definition?)),
        }
    }
}
