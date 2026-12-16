//! Who sent a call, and whether polkit lets them have what they asked for.

use std::collections::HashMap;

use zbus::{
    Connection, fdo,
    message::{Flags, Header},
    names::{BusName, UniqueName},
    zvariant::Value,
};

use crate::{Action, proxies::AuthorityProxy};

/// Who sent a call: their unique bus name, which polkit identifies them
/// by, and their uid, which the log uses.
pub(super) struct Caller {
    name: UniqueName<'static>,
    pub(super) uid: u32,
    /// Whether the call allows polkit to ask them to authenticate.
    interactive: bool,
}

/// `AllowUserInteraction`, polkit's only flag.
#[derive(Clone, Copy)]
enum Flag {
    None = 0,
    AllowUserInteraction = 1,
}

impl Caller {
    pub(super) async fn of(connection: &Connection, header: &Header<'_>) -> fdo::Result<Self> {
        let name = header
            .sender()
            .ok_or_else(|| fdo::Error::AccessDenied("the call has no sender".to_owned()))?
            .to_owned();
        let uid = fdo::DBusProxy::new(connection)
            .await?
            .get_connection_unix_user(BusName::Unique(name.clone()))
            .await?;
        let interactive = header
            .primary()
            .flags()
            .contains(Flags::AllowInteractiveAuth);
        Ok(Self {
            name,
            uid,
            interactive,
        })
    }

    /// Asks polkit whether this caller may do `action`, letting it ask them
    /// to authenticate when their call allowed that. `details` fill in the
    /// `$(...)` of the action's message.
    pub(super) async fn authorize(
        &self,
        connection: &Connection,
        action: Action,
        details: HashMap<&str, &str>,
    ) -> fdo::Result<()> {
        let subject = (
            "system-bus-name",
            HashMap::from([("name", Value::from(self.name.as_str()))]),
        );
        let flags = if self.interactive {
            Flag::AllowUserInteraction
        } else {
            Flag::None
        };
        let (authorized, challenge, _) = AuthorityProxy::new(connection)
            .await
            .map_err(Relay::bus)?
            .check_authorization(&subject, action.id(), &details, flags as u32, "")
            .await
            .map_err(Relay::bus)?;
        let id = action.id();
        if authorized {
            Ok(())
        } else if challenge {
            Err(fdo::Error::InteractiveAuthorizationRequired(format!(
                "{id} needs an administrator to authenticate"
            )))
        } else {
            Err(fdo::Error::AccessDenied(format!("not allowed to {id}")))
        }
    }
}

/// How the daemon passes a failed bus call on to its own caller.
pub(super) struct Relay;

impl Relay {
    pub(super) fn bus(error: zbus::Error) -> fdo::Error {
        match error {
            zbus::Error::FDO(error) => *error,
            error => fdo::Error::Failed(error.to_string()),
        }
    }
}
