//! Fixed numbers of the rule, as enums rather than constants.

/// Tunnel ports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
pub enum TunnelPort {
    /// The port an edge binds unless its advert says otherwise
    /// (`losos.edgeGateway.tunnelBindPort`'s default). Used for a LAN edge
    /// whose advert carries no `tunnel=` record.
    Default = 2333,
}

impl TunnelPort {
    /// The port number.
    #[must_use]
    pub fn number(self) -> u16 {
        self as u16
    }
}

/// Upper bounds on what one answer may carry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum Limit {
    /// Most official edges read off one answer.
    Officials = 64,
}

impl Limit {
    /// The bound as a count.
    #[must_use]
    pub fn count(self) -> usize {
        self as usize
    }
}
