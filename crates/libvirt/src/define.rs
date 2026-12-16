//! Machines that stay: `virDomainDefineXML` and `virDomainUndefineFlags`.

use crate::{Connection, Decoder, Domain, Encoder, Procedure, Result};

/// `virDomainUndefineFlagsValues`, what goes with a machine's definition.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Undefine {
    /// `VIR_DOMAIN_UNDEFINE_NVRAM`: the UEFI variables libvirt keeps for it.
    Nvram,
    /// `VIR_DOMAIN_UNDEFINE_TPM`: the state of its TPM.
    Tpm,
}

impl Undefine {
    /// The bit in the call's flags word.
    #[must_use]
    pub fn bit(self) -> u32 {
        match self {
            Undefine::Nvram => 4,
            Undefine::Tpm => 32,
        }
    }
}

impl Connection {
    /// `virDomainDefineXML`: gives libvirt a machine to keep, from its XML,
    /// or replaces the definition of the machine of that name. It does not
    /// start it.
    ///
    /// # Errors
    /// The socket, or what the daemon says.
    pub fn define_domain_xml(&self, xml: &str) -> Result<Domain> {
        // remote_domain_define_xml_args { remote_nonnull_string xml; }
        let mut args = Encoder::default();
        args.string(xml);
        let reply = self.call(Procedure::DomainDefineXml, args)?;
        Domain::decode(&mut Decoder::new(&reply))
    }

    /// `virDomainUndefineFlags`: forgets the machine, and what `with` names
    /// of what libvirt kept for it. Its disks are not touched.
    ///
    /// # Errors
    /// The socket, or what the daemon says.
    pub fn undefine_domain(&self, domain: &Domain, with: &[Undefine]) -> Result<()> {
        // remote_domain_undefine_flags_args { dom; unsigned int flags; }
        let mut args = domain.args();
        args.u32(with.iter().fold(0, |bits, flag| bits | flag.bit()));
        self.call(Procedure::DomainUndefineFlags, args).map(drop)
    }
}
