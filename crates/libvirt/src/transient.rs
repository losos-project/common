//! Machines nobody defined: `virDomainCreateXML`.

use crate::{Connection, Decoder, Domain, Encoder, Procedure, Result};

/// `virDomainCreateFlags`, how [`Connection::domain_create_xml`] starts a
/// machine.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StartFlag {
    /// `VIR_DOMAIN_START_AUTODESTROY`: destroy the machine when the
    /// connection that started it closes.
    AutoDestroy,
}

impl StartFlag {
    /// The bit in the call's flags word.
    #[must_use]
    pub fn bit(self) -> u32 {
        match self {
            StartFlag::AutoDestroy => 2,
        }
    }
}

impl Connection {
    /// `virDomainCreateXML`: starts a machine nobody defined, from its XML.
    /// [`StartFlag::AutoDestroy`] ties it to this connection.
    ///
    /// # Errors
    /// The socket, or what the daemon says.
    pub fn domain_create_xml(&self, xml: &str, flags: &[StartFlag]) -> Result<Domain> {
        // remote_domain_create_xml_args { remote_nonnull_string xml_desc;
        // unsigned int flags; }
        let mut args = Encoder::default();
        args.string(xml)
            .u32(flags.iter().fold(0, |bits, flag| bits | flag.bit()));
        let reply = self.call(Procedure::DomainCreateXml, args)?;
        Domain::decode(&mut Decoder::new(&reply))
    }
}
