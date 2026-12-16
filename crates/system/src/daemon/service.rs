//! The `org.losos1.System` object: what a caller may ask for.

use std::{collections::HashMap, sync::Arc};

use zbus::{Connection, fdo, interface, message::Header};

use super::{activity::Activity, caller::Caller, job::Job, log::Log};
use crate::{Action, Unit, Verb};

/// The units an update starts, which differ between the systems.
#[derive(Clone, Debug)]
pub struct UpdateUnits {
    /// Installs the newest version.
    pub install: Unit,
    /// Reboots into it, and does nothing when nothing was installed.
    pub reboot: Unit,
}

/// The object the daemon serves.
pub(super) struct System {
    pub(super) activity: Arc<Activity>,
    pub(super) update: UpdateUnits,
}

#[interface(name = "org.losos1.System")]
impl System {
    /// Starts, stops, restarts or reloads `unit`, and returns once
    /// systemd's job for it has finished.
    async fn manage(
        &self,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
        verb: String,
        unit: String,
    ) -> fdo::Result<()> {
        let _busy = self.activity.enter();
        let verb = Verb::from_name(&verb)
            .ok_or_else(|| fdo::Error::InvalidArgs(format!("{verb:?} is not a verb")))?;
        let unit = Unit::parse(&unit).map_err(fdo::Error::InvalidArgs)?;
        let caller = Caller::of(connection, &header).await?;
        let details = HashMap::from([("verb", verb.as_str()), ("unit", unit.as_str())]);
        caller
            .authorize(connection, Action::ManageUnits, details)
            .await?;
        Log::Info.line(&format!(
            "uid {}: {} {}",
            caller.uid,
            verb.as_str(),
            unit.as_str()
        ));
        Job { verb, unit: &unit }.run(connection).await
    }

    /// Installs the newest version of the system, and reboots into it when
    /// `reboot` is set and there was one.
    async fn update(
        &self,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
        reboot: bool,
    ) -> fdo::Result<()> {
        let _busy = self.activity.enter();
        let caller = Caller::of(connection, &header).await?;
        caller
            .authorize(connection, Action::Update, HashMap::new())
            .await?;
        Log::Info.line(&format!(
            "uid {}: updating the system, reboot {reboot}",
            caller.uid
        ));
        let verb = Verb::Start;
        Job {
            verb,
            unit: &self.update.install,
        }
        .run(connection)
        .await?;
        if reboot {
            Job {
                verb,
                unit: &self.update.reboot,
            }
            .run(connection)
            .await?;
        }
        Ok(())
    }
}
