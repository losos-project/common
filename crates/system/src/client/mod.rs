//! The client half: asks the daemon, and lets polkit ask the person.
//!
//! Each call carries D-Bus's allow-interactive-authorization flag, so
//! polkit may ask the person to authenticate: through their desktop's agent
//! when one is registered for their session, otherwise through
//! [`Terminal`] for the length of the call, as systemctl does.

mod terminal;

pub use terminal::Terminal;
use zbus::{
    blocking::{Connection, Proxy},
    proxy::MethodFlags,
};

use crate::{Endpoint, Failure, Unit, Verb};

/// A connection to the system bus and what to say over it.
pub struct Client(Connection);

impl Client {
    /// Connects to the system bus.
    ///
    /// # Errors
    ///
    /// The bus cannot be reached.
    pub fn connect() -> Result<Self, Failure> {
        Connection::system()
            .map(Self)
            .map_err(|error| Failure::new(format!("cannot reach the system bus: {error}")))
    }

    /// Starts, stops, restarts or reloads a unit.
    ///
    /// # Errors
    ///
    /// The unit name is not one, the daemon cannot be reached, polkit said
    /// no, or the job failed.
    pub fn manage(&self, verb: Verb, unit: &str) -> Result<(), Failure> {
        let unit = Unit::parse(unit).map_err(Failure::new)?;
        let _agent = Terminal::start();
        self.call("Manage", &(verb.as_str(), unit.as_str()))
    }

    /// Installs the newest version of the system, and reboots into it when
    /// asked and there was one.
    ///
    /// # Errors
    ///
    /// The daemon cannot be reached, polkit said no, or the update failed.
    pub fn update(&self, reboot: bool) -> Result<(), Failure> {
        let _agent = Terminal::start();
        self.call("Update", &(reboot,))
    }

    fn call(
        &self,
        method: &str,
        body: &(impl zbus::export::serde::Serialize + zbus::zvariant::DynamicType),
    ) -> Result<(), Failure> {
        let proxy = Proxy::new(
            &self.0,
            Endpoint::Name.as_str(),
            Endpoint::Path.as_str(),
            Endpoint::Interface.as_str(),
        )?;
        let flags = MethodFlags::AllowInteractiveAuth.into();
        match proxy.call_with_flags::<_, _, ()>(method, flags, body) {
            Ok(_) => Ok(()),
            Err(zbus::Error::MethodError(name, message, _)) => {
                let message = message.unwrap_or_else(|| name.to_string());
                Err(Self::explain(name.as_str(), message))
            }
            Err(error) => Err(Failure::from(error)),
        }
    }

    /// The daemon's refusal, with what the person can do about it.
    fn explain(name: &str, message: String) -> Failure {
        match name {
            "org.freedesktop.DBus.Error.AccessDenied"
            | "org.freedesktop.DBus.Error.InteractiveAuthorizationRequired" => {
                Failure::new(message).with_help(
                    "an administrator has to authenticate; polkit asks through the desktop, \
                     or in this terminal when nothing else can",
                )
            }
            "org.freedesktop.DBus.Error.ServiceUnknown" => Failure::new(message)
                .with_help("the system service is not installed on this machine"),
            _ => Failure::new(message),
        }
    }
}
