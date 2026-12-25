//! Why a call failed.

use core::fmt;
use std::io;

use crate::Decoder;

/// A `Result` that fails with this crate's [`Error`].
pub type Result<T, E = Error> = core::result::Result<T, E>;

/// Why a call failed.
#[derive(Debug)]
pub enum Error {
    /// The socket: no daemon, no permission, or it went away.
    Io(io::Error),
    /// The daemon said something this does not understand.
    Protocol(String),
    /// The daemon wants authentication this cannot give.
    Auth(String),
    /// libvirt reported an error: a `virErrorNumber` and its message.
    Libvirt {
        /// The `virErrorNumber`.
        code: i32,
        /// The message alone, as `virErrorPtr->message` has it.
        message: String,
    },
}

/// The `virErrorNumber`s a caller tells apart.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ErrorCode {
    /// `VIR_ERR_NO_DOMAIN`: no machine of that name.
    NoDomain,
    /// `VIR_ERR_NO_STORAGE_POOL`: no pool of that name.
    NoStoragePool,
    /// `VIR_ERR_NO_STORAGE_VOL`: no volume of that name in the pool.
    NoStorageVol,
    /// `VIR_ERR_OPERATION_INVALID`: not applicable now, such as a guest
    /// agent call to a machine that is not running.
    OperationInvalid,
    /// `VIR_ERR_AGENT_UNRESPONSIVE`: the guest agent did not answer.
    AgentUnresponsive,
    /// `VIR_ERR_DEVICE_MISSING`: the machine has no such device.
    DeviceMissing,
}

impl ErrorCode {
    /// The number libvirt reports it as.
    #[must_use]
    pub fn number(self) -> i32 {
        match self {
            ErrorCode::NoDomain => 42,
            ErrorCode::NoStoragePool => 49,
            ErrorCode::NoStorageVol => 50,
            ErrorCode::OperationInvalid => 55,
            ErrorCode::AgentUnresponsive => 86,
            ErrorCode::DeviceMissing => 99,
        }
    }
}

impl Error {
    /// A reply that is not what the protocol allows.
    #[must_use]
    pub fn protocol(what: impl Into<String>) -> Error {
        Error::Protocol(what.into())
    }

    /// libvirt's error number, for an error libvirt reported.
    #[must_use]
    pub fn code(&self) -> Option<i32> {
        match self {
            Error::Libvirt { code, .. } => Some(*code),
            _ => None,
        }
    }

    /// Whether libvirt reported `code`.
    #[must_use]
    pub fn is(&self, code: ErrorCode) -> bool {
        self.code() == Some(code.number())
    }

    /// The message alone, as `virErrorPtr->message` has it.
    #[must_use]
    pub fn message(&self) -> String {
        match self {
            Error::Libvirt { message, .. } => message.clone(),
            other => other.to_string(),
        }
    }

    /// A call that does not fit in a libvirt message.
    pub(crate) fn too_long() -> Error {
        Error::protocol("a call larger than libvirt takes")
    }

    /// `remote_error`: code, domain, message, level, and four more fields
    /// that only say which object the error is about.
    pub(crate) fn from_reply(body: &mut Decoder) -> Error {
        let code = body.i32();
        let _domain = body.i32();
        match (code, body.optional_string()) {
            (Ok(code), Ok(message)) => Error::Libvirt {
                code,
                message: message.unwrap_or_default(),
            },
            (Err(error), _) | (_, Err(error)) => error,
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(error) => write!(f, "cannot reach libvirt: {error}"),
            Error::Protocol(what) => write!(f, "libvirt's reply is not understood: {what}"),
            Error::Auth(what) => write!(f, "libvirt wants authentication: {what}"),
            Error::Libvirt { message, .. } => f.write_str(message),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Io(error) => Some(error),
            _ => None,
        }
    }
}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Error {
        Error::Io(error)
    }
}
