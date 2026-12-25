//! Programs and procedures.

/// A libvirt RPC program.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Program {
    /// `REMOTE_PROGRAM`.
    Remote,
    /// `QEMU_PROGRAM`.
    Qemu,
}

impl Program {
    /// The program number in a header.
    #[must_use]
    pub fn number(self) -> u32 {
        match self {
            Program::Remote => 0x2000_8086,
            Program::Qemu => 0x2000_8087,
        }
    }
}

/// A procedure this speaks, from `remote_procedure` or `qemu_procedure`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Procedure {
    /// `REMOTE_PROC_CONNECT_OPEN`.
    ConnectOpen,
    /// `REMOTE_PROC_DOMAIN_CREATE`.
    DomainCreate,
    /// `REMOTE_PROC_DOMAIN_CREATE_XML`.
    DomainCreateXml,
    /// `REMOTE_PROC_DOMAIN_DESTROY`.
    DomainDestroy,
    /// `REMOTE_PROC_DOMAIN_GET_XML_DESC`.
    DomainGetXmlDesc,
    /// `REMOTE_PROC_DOMAIN_LOOKUP_BY_NAME`.
    DomainLookupByName,
    /// `REMOTE_PROC_DOMAIN_SHUTDOWN`.
    DomainShutdown,
    /// `REMOTE_PROC_AUTH_LIST`.
    AuthList,
    /// `REMOTE_PROC_AUTH_POLKIT`.
    AuthPolkit,
    /// `REMOTE_PROC_DOMAIN_IS_ACTIVE`.
    DomainIsActive,
    /// `REMOTE_PROC_DOMAIN_GET_STATE`.
    DomainGetState,
    /// `REMOTE_PROC_CONNECT_LIST_ALL_DOMAINS`.
    ConnectListAllDomains,
    /// `REMOTE_PROC_DOMAIN_DEFINE_XML`.
    DomainDefineXml,
    /// `REMOTE_PROC_DOMAIN_UNDEFINE_FLAGS`.
    DomainUndefineFlags,
    /// `REMOTE_PROC_DOMAIN_ATTACH_DEVICE_FLAGS`.
    DomainAttachDeviceFlags,
    /// `REMOTE_PROC_DOMAIN_DETACH_DEVICE_FLAGS`.
    DomainDetachDeviceFlags,
    /// `REMOTE_PROC_DOMAIN_INTERFACE_ADDRESSES`.
    DomainInterfaceAddresses,
    /// `REMOTE_PROC_STORAGE_POOL_REFRESH`.
    StoragePoolRefresh,
    /// `REMOTE_PROC_STORAGE_POOL_LOOKUP_BY_NAME`.
    StoragePoolLookupByName,
    /// `REMOTE_PROC_STORAGE_VOL_CREATE_XML`.
    StorageVolCreateXml,
    /// `REMOTE_PROC_STORAGE_VOL_DELETE`.
    StorageVolDelete,
    /// `REMOTE_PROC_STORAGE_VOL_LOOKUP_BY_NAME`.
    StorageVolLookupByName,
    /// `REMOTE_PROC_STORAGE_VOL_UPLOAD`.
    StorageVolUpload,
    /// `QEMU_PROC_DOMAIN_AGENT_COMMAND`.
    QemuDomainAgentCommand,
}

impl Procedure {
    /// The program the procedure belongs to.
    #[must_use]
    pub fn program(self) -> Program {
        match self {
            Procedure::QemuDomainAgentCommand => Program::Qemu,
            _ => Program::Remote,
        }
    }

    /// The procedure number in a header.
    #[must_use]
    pub fn number(self) -> i32 {
        match self {
            Procedure::ConnectOpen => 1,
            Procedure::QemuDomainAgentCommand => 3,
            Procedure::DomainCreate => 9,
            Procedure::DomainCreateXml => 10,
            Procedure::DomainDestroy => 12,
            Procedure::DomainGetXmlDesc => 14,
            Procedure::DomainLookupByName => 23,
            Procedure::DomainShutdown => 33,
            Procedure::AuthList => 66,
            Procedure::AuthPolkit => 70,
            Procedure::DomainIsActive => 150,
            Procedure::DomainGetState => 212,
            Procedure::ConnectListAllDomains => 273,
            Procedure::DomainDefineXml => 11,
            Procedure::DomainUndefineFlags => 231,
            Procedure::DomainAttachDeviceFlags => 160,
            Procedure::DomainDetachDeviceFlags => 161,
            Procedure::DomainInterfaceAddresses => 353,
            Procedure::StoragePoolRefresh => 83,
            Procedure::StoragePoolLookupByName => 84,
            Procedure::StorageVolCreateXml => 93,
            Procedure::StorageVolDelete => 94,
            Procedure::StorageVolLookupByName => 95,
            Procedure::StorageVolUpload => 208,
        }
    }
}
