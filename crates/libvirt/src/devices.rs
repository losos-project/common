//! Devices plugged into and pulled out of a running machine, and the
//! addresses libvirt's DHCP gave its network cards.

use std::net::IpAddr;

use crate::{Connection, Decoder, Domain, Encoder, Limit, Procedure, Result};

/// `virDomainModificationImpact`, what a change to a machine's devices
/// applies to.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Affect {
    /// `VIR_DOMAIN_AFFECT_LIVE`: the machine as it runs now.
    Live,
}

impl Affect {
    /// The bit in the call's flags word.
    #[must_use]
    pub fn bit(self) -> u32 {
        match self {
            Affect::Live => 1,
        }
    }
}

/// `virDomainInterfaceAddressesSource`, whom to ask for the addresses.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AddressSource {
    /// `VIR_DOMAIN_INTERFACE_ADDRESSES_SRC_LEASE`: libvirt's DHCP server.
    Lease,
}

impl AddressSource {
    /// The number in the call.
    #[must_use]
    pub fn number(self) -> u32 {
        match self {
            AddressSource::Lease => 0,
        }
    }
}

impl Connection {
    /// `virDomainAttachDeviceFlags`: plugs in the device `xml` describes.
    ///
    /// # Errors
    /// The socket, or what the daemon says.
    pub fn attach_device(&self, domain: &Domain, xml: &str, to: Affect) -> Result<()> {
        self.change_device(Procedure::DomainAttachDeviceFlags, domain, xml, to)
    }

    /// `virDomainDetachDeviceFlags`: pulls out the device `xml` describes.
    ///
    /// # Errors
    /// The socket, or what the daemon says: `DeviceMissing` for a device
    /// the machine does not have.
    pub fn detach_device(&self, domain: &Domain, xml: &str, from: Affect) -> Result<()> {
        self.change_device(Procedure::DomainDetachDeviceFlags, domain, xml, from)
    }

    /// Both take { dom; `remote_nonnull_string` xml; unsigned int flags; }.
    fn change_device(
        &self,
        procedure: Procedure,
        domain: &Domain,
        xml: &str,
        affect: Affect,
    ) -> Result<()> {
        let mut args = domain.args();
        args.string(xml).u32(affect.bit());
        self.call(procedure, args).map(drop)
    }

    /// `virDomainInterfaceAddresses`: the machine's addresses, of all its
    /// cards in order. One that is not an address is left out.
    ///
    /// # Errors
    /// The socket, or what the daemon says.
    pub fn domain_addresses(&self, domain: &Domain, source: AddressSource) -> Result<Vec<IpAddr>> {
        // remote_domain_interface_addresses_args { dom; unsigned int source;
        // unsigned int flags; }
        let mut args: Encoder = domain.args();
        args.u32(source.number()).u32(0);
        let reply = self.call(Procedure::DomainInterfaceAddresses, args)?;
        let mut reply = Decoder::new(&reply);
        let mut addresses = Vec::new();
        for _ in 0..reply.count(Limit::Interfaces.get())? {
            let _name = reply.string()?;
            let _hwaddr = reply.optional_string()?;
            for _ in 0..reply.count(Limit::InterfaceAddresses.get())? {
                let _kind = reply.i32()?;
                addresses.extend(reply.string()?.parse::<IpAddr>().ok());
                let _prefix = reply.u32()?;
            }
        }
        Ok(addresses)
    }
}
