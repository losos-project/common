//! Bounds and authentication kinds.

/// The bounds the protocol declares, which keep a confused peer from
/// making this allocate what the message does not hold.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Limit {
    /// The header's six words, in bytes.
    Header,
    /// `VIR_NET_MESSAGE_MAX`, the most a message may hold.
    Message,
    /// `REMOTE_DOMAIN_LIST_MAX`.
    Domains,
    /// `REMOTE_DOMAIN_INTERFACE_MAX`.
    Interfaces,
    /// `REMOTE_DOMAIN_IP_ADDR_MAX`.
    InterfaceAddresses,
    /// `REMOTE_AUTH_TYPE_LIST_MAX`.
    AuthTypes,
}

impl Limit {
    /// The bound as the protocol writes it.
    #[must_use]
    pub fn get(self) -> u32 {
        match self {
            Limit::Header => 24,
            Limit::Message => 33_554_432,
            Limit::Domains => 16384,
            Limit::Interfaces | Limit::InterfaceAddresses => 2048,
            Limit::AuthTypes => 20,
        }
    }

    /// The bound as a size.
    #[must_use]
    pub fn size(self) -> usize {
        usize::try_from(self.get()).unwrap_or(usize::MAX)
    }
}

/// `enum remote_auth_type`, the kinds a unix socket offers.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AuthType {
    /// `REMOTE_AUTH_NONE`.
    None,
    /// `REMOTE_AUTH_POLKIT`.
    Polkit,
}

impl AuthType {
    /// The number in an `AUTH_LIST` reply.
    #[must_use]
    pub fn number(self) -> u32 {
        match self {
            AuthType::None => 0,
            AuthType::Polkit => 2,
        }
    }
}
