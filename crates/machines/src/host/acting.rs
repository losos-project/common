//! Starting, stopping and changing a machine, by whoever has it: the keeper
//! (`losos-machine-keeper`), or libvirt.

use std::{net::IpAddr, time::Duration};

use losos_libvirt::{AddressSource, Affect, Connection, Domain, ErrorCode};

use crate::{Error, Keeper, Machines, Result};

impl Machines {
    /// Starts the machine `name`. One that runs already is left alone.
    ///
    /// # Errors
    /// There is no such machine, or it does not start.
    pub fn start(&self, name: &str) -> Result<()> {
        if self.kept.has(name) {
            return self.keeper()?.start(name);
        }
        let (libvirt, domain) = self.domain(name)?;
        if domain.id >= 0 {
            return Ok(());
        }
        Ok(libvirt.domain_create(&domain)?)
    }

    /// Starts a machine that libvirt forgets once it stops.
    ///
    /// # Errors
    /// libvirt could not start it.
    pub fn start_once(&self, definition: &str) -> Result<()> {
        self.libvirt()?.domain_create_xml(definition, &[])?;
        Ok(())
    }

    /// Asks the running machine `name` to shut down, as its power button would,
    /// and does not wait for it.
    ///
    /// # Errors
    /// There is no such machine, or it could not be asked.
    pub fn shut_down(&self, name: &str) -> Result<()> {
        if self.kept.has(name) {
            return self.keeper()?.shut_down(name);
        }
        let (libvirt, domain) = self.domain(name)?;
        Ok(libvirt.domain_shutdown(&domain)?)
    }

    /// Stops the machine `name` at once, without asking it.
    ///
    /// # Errors
    /// There is no such machine, or it could not be stopped.
    pub fn stop_now(&self, name: &str) -> Result<()> {
        if self.kept.has(name) {
            return self.keeper()?.power_off(name);
        }
        let (libvirt, domain) = self.domain(name)?;
        Ok(libvirt.domain_destroy(&domain)?)
    }

    /// Has the guest agent in the machine `name` do `command`, for at most
    /// `patience`, and gives what it wrote back.
    ///
    /// # Errors
    /// There is no such machine, or its agent has not answered in time.
    pub fn agent(&self, name: &str, command: &str, patience: Duration) -> Result<String> {
        if self.kept.has(name) {
            return self.keeper()?.agent(name, command, patience);
        }
        let (libvirt, domain) = self.domain(name)?;
        let seconds = i32::try_from(patience.as_secs()).unwrap_or(i32::MAX);
        match libvirt.qemu_agent_command(&domain, command, seconds) {
            Err(error)
                if error.is(ErrorCode::AgentUnresponsive)
                    || error.is(ErrorCode::OperationInvalid) =>
            {
                Err(Error::Silent(error.message()))
            }
            answer => Ok(answer?.unwrap_or_default()),
        }
    }

    /// The SPICE socket of the machine `name`'s screen, for this account until
    /// the machine is off. None of one that libvirt runs, which hands its
    /// screen to clients of its own.
    ///
    /// # Errors
    /// It does not run, or has no screen.
    pub fn screen(&self, name: &str) -> Result<Option<String>> {
        if !self.kept.has(name) {
            return Ok(None);
        }
        self.keeper()?.screen(name).map(Some)
    }

    /// Whether the running machine `name` is `running`, `paused` or
    /// `suspended`, and whether its guest agent has started. None of one that
    /// libvirt runs, whose definition says it.
    ///
    /// # Errors
    /// It does not run.
    pub fn status(&self, name: &str) -> Result<Option<(String, bool)>> {
        if !self.kept.has(name) {
            return Ok(None);
        }
        self.keeper()?.status(name).map(Some)
    }

    /// Plugs `device`, as libvirt's XML describes one, into its running
    /// machine `name`.
    ///
    /// # Errors
    /// There is no such machine, or libvirt could not.
    pub fn plug(&self, name: &str, device: &str) -> Result<()> {
        let (libvirt, domain) = self.domain(name)?;
        Ok(libvirt.attach_device(&domain, device, Affect::Live)?)
    }

    /// Unplugs it again. One that is gone already is no failure.
    ///
    /// # Errors
    /// There is no such machine, or libvirt could not.
    pub fn unplug(&self, name: &str, device: &str) -> Result<()> {
        let (libvirt, domain) = self.domain(name)?;
        match libvirt.detach_device(&domain, device, Affect::Live) {
            Err(error) if error.is(ErrorCode::DeviceMissing) => Ok(()),
            done => Ok(done?),
        }
    }

    /// The addresses DHCP gave the machine `name`.
    ///
    /// # Errors
    /// There is no such machine, or its addresses are not known.
    pub fn addresses(&self, name: &str) -> Result<Vec<IpAddr>> {
        if self.kept.has(name) {
            let addresses = self.keeper()?.addresses(name)?;
            return Ok(addresses
                .iter()
                .filter_map(|one| one.parse().ok())
                .collect());
        }
        let (libvirt, domain) = self.domain(name)?;
        Ok(libvirt.domain_addresses(&domain, AddressSource::Lease)?)
    }

    /// One connection for all that is asked of it, made with the first.
    fn keeper(&self) -> Result<&Keeper> {
        if let Some(keeper) = self.keeper.get() {
            return Ok(keeper);
        }
        let keeper = Keeper::open()?;
        Ok(self.keeper.get_or_init(|| keeper))
    }

    fn libvirt(&self) -> Result<&Connection> {
        self.libvirt
            .as_ref()
            .ok_or_else(|| Error::Keeper("there is no libvirt on this computer".to_owned()))
    }

    fn domain(&self, name: &str) -> Result<(&Connection, Domain)> {
        let missing = || Error::NoMachine(name.to_owned());
        let libvirt = self.libvirt.as_ref().ok_or_else(missing)?;
        match libvirt.lookup_domain_by_name(name) {
            Err(error) if error.is(ErrorCode::NoDomain) => Err(missing()),
            domain => Ok((libvirt, domain?)),
        }
    }
}
