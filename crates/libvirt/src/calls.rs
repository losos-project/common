//! The calls on a machine, each one message out and one back.

use crate::{Connection, Decoder, Domain, Encoder, Limit, Procedure, Result};

impl Connection {
    /// `virConnectListAllDomains` with no flags: every machine libvirt keeps
    /// a definition of, and any it runs without one.
    ///
    /// # Errors
    /// The socket, or what the daemon says.
    pub fn list_all_domains(&self) -> Result<Vec<Domain>> {
        // remote_connect_list_all_domains_args { int need_results;
        // unsigned int flags; }
        let mut args = Encoder::default();
        args.i32(1).u32(0);
        let reply = self.call(Procedure::ConnectListAllDomains, args)?;
        // ..._ret { remote_nonnull_domain domains<>; unsigned int ret; }
        let mut reply = Decoder::new(&reply);
        (0..reply.count(Limit::Domains.get())?)
            .map(|_| Domain::decode(&mut reply))
            .collect()
    }

    /// `virDomainLookupByName`.
    ///
    /// # Errors
    /// The socket, or what the daemon says: `NoDomain` for an unknown name.
    pub fn lookup_domain_by_name(&self, name: &str) -> Result<Domain> {
        let mut args = Encoder::default();
        args.string(name);
        let reply = self.call(Procedure::DomainLookupByName, args)?;
        Domain::decode(&mut Decoder::new(&reply))
    }

    /// `virDomainGetState`: the state, a `virDomainState`, and why.
    ///
    /// # Errors
    /// The socket, or what the daemon says.
    pub fn domain_state(&self, domain: &Domain) -> Result<(u32, u32)> {
        // remote_domain_get_state_args { dom; unsigned int flags; }
        let mut args = domain.args();
        args.u32(0);
        let reply = self.call(Procedure::DomainGetState, args)?;
        let mut reply = Decoder::new(&reply);
        Ok((reply.u32()?, reply.u32()?))
    }

    /// `virDomainGetXMLDesc` with no flags: the live definition.
    ///
    /// # Errors
    /// The socket, or what the daemon says.
    pub fn domain_xml(&self, domain: &Domain) -> Result<String> {
        let mut args = domain.args();
        args.u32(0);
        let reply = self.call(Procedure::DomainGetXmlDesc, args)?;
        Decoder::new(&reply).string()
    }

    /// `virDomainIsActive`.
    ///
    /// # Errors
    /// The socket, or what the daemon says.
    pub fn domain_is_active(&self, domain: &Domain) -> Result<bool> {
        let reply = self.call(Procedure::DomainIsActive, domain.args())?;
        Ok(Decoder::new(&reply).i32()? != 0)
    }

    /// `virDomainCreate`: starts the machine.
    ///
    /// # Errors
    /// The socket, or what the daemon says.
    pub fn domain_create(&self, domain: &Domain) -> Result<()> {
        self.call(Procedure::DomainCreate, domain.args()).map(drop)
    }

    /// `virDomainShutdown`: presses the machine's power button.
    ///
    /// # Errors
    /// The socket, or what the daemon says.
    pub fn domain_shutdown(&self, domain: &Domain) -> Result<()> {
        self.call(Procedure::DomainShutdown, domain.args())
            .map(drop)
    }

    /// `virDomainDestroy`: pulls its plug.
    ///
    /// # Errors
    /// The socket, or what the daemon says.
    pub fn domain_destroy(&self, domain: &Domain) -> Result<()> {
        self.call(Procedure::DomainDestroy, domain.args()).map(drop)
    }

    /// `virDomainQemuAgentCommand`: sends `command`, a QMP-style JSON
    /// object, to the guest agent and waits up to `timeout` seconds.
    ///
    /// # Errors
    /// The socket, or what the daemon says: `AgentUnresponsive` for no answer.
    pub fn qemu_agent_command(
        &self,
        domain: &Domain,
        command: &str,
        timeout: i32,
    ) -> Result<Option<String>> {
        // qemu_domain_agent_command_args { dom; remote_nonnull_string cmd;
        // int timeout; unsigned int flags; }
        let mut args = domain.args();
        args.string(command).i32(timeout).u32(0);
        let reply = self.call(Procedure::QemuDomainAgentCommand, args)?;
        Decoder::new(&reply).optional_string()
    }
}
