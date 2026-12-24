//! Asking systemd to do something to a unit and waiting for it to finish.

use futures_lite::StreamExt;
use zbus::{Connection, fdo, zvariant::OwnedObjectPath};

use super::{caller::Relay, log::Log};
use crate::{
    Unit, Verb,
    proxies::{JobRemovedStream, ManagerProxy},
};

/// One unit job, from the request to systemd's answer.
pub(super) struct Job<'a> {
    pub(super) verb: Verb,
    pub(super) unit: &'a Unit,
}

impl Job<'_> {
    /// Asks systemd to do this and waits for its job to finish.
    pub(super) async fn run(&self, connection: &Connection) -> fdo::Result<()> {
        let manager = ManagerProxy::new(connection).await.map_err(Relay::bus)?;
        Self::subscribe(&manager).await;
        // Listening starts before the job does, so its end cannot be missed.
        let mut removed = manager.receive_job_removed().await.map_err(Relay::bus)?;
        let (name, mode) = (self.unit.as_str(), "replace");
        let job = match self.verb {
            Verb::Start => manager.start_unit(name, mode).await,
            Verb::Stop => manager.stop_unit(name, mode).await,
            Verb::Restart => manager.restart_unit(name, mode).await,
            Verb::Reload => manager.reload_unit(name, mode).await,
        }
        .map_err(|error| self.refused(error))?;
        match Self::result(&mut removed, &job).await?.as_str() {
            "done" => Ok(()),
            result => Err(fdo::Error::Failed(format!(
                "{} {name}: {result}; an administrator can see why with journalctl -u {name}",
                self.verb.as_str()
            ))),
        }
    }

    /// Why systemd did not take the job. Its caller has already been let
    /// through, so a refusal here is polkit keeping the unit from this
    /// daemon (`neverStart`, `neverStop`), and no password changes that.
    fn refused(&self, error: zbus::Error) -> fdo::Error {
        match &error {
            zbus::Error::MethodError(name, ..)
                if matches!(
                    name.as_str(),
                    "org.freedesktop.DBus.Error.AccessDenied"
                        | "org.freedesktop.DBus.Error.InteractiveAuthorizationRequired"
                ) =>
            {
                fdo::Error::Failed(format!(
                    "{} {} is not allowed on this system",
                    self.verb.as_str(),
                    self.unit.as_str()
                ))
            }
            _ => Relay::bus(error),
        }
    }

    /// systemd sends job signals only to clients that asked. A failure to
    /// ask means waiting on signals that may not come, so it is logged.
    async fn subscribe(manager: &ManagerProxy<'_>) {
        if let Err(error) = manager.subscribe().await {
            Log::Warning.line(&format!("cannot subscribe to systemd's signals: {error}"));
        }
    }

    /// How `job` ended, from the `JobRemoved` signals in `removed`.
    async fn result(removed: &mut JobRemovedStream, job: &OwnedObjectPath) -> fdo::Result<String> {
        while let Some(signal) = removed.next().await {
            let args = signal.args().map_err(Relay::bus)?;
            if args.job() == &job.as_ref() {
                return Ok((*args.result()).to_owned());
            }
        }
        Err(fdo::Error::Failed(
            "lost systemd before the job finished".to_owned(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use zbus::{Message, names::OwnedErrorName};

    use super::*;

    /// What a caller is told when systemd answers with the error `name`.
    fn told(name: &str) -> String {
        let answer = Message::method_call("/", "StopUnit").and_then(|call| call.build(&()));
        let name = OwnedErrorName::try_from(name).unwrap();
        let error = zbus::Error::MethodError(name, Some("systemd's words".into()), answer.unwrap());
        let unit = Unit::parse("guard").unwrap();
        let verb = Verb::Stop;
        Job { verb, unit: &unit }.refused(error).to_string()
    }

    #[test]
    fn a_unit_kept_from_the_daemon_does_not_read_as_a_missing_password() {
        for name in ["AccessDenied", "InteractiveAuthorizationRequired"] {
            let said = told(&format!("org.freedesktop.DBus.Error.{name}"));
            assert!(
                said.contains("stop guard.service is not allowed on this system"),
                "{said}"
            );
        }
        assert!(told("org.freedesktop.systemd1.NoSuchUnit").contains("systemd's words"));
    }
}
