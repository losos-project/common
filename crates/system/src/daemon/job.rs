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
        .map_err(Relay::bus)?;
        match Self::result(&mut removed, &job).await?.as_str() {
            "done" => Ok(()),
            result => Err(fdo::Error::Failed(format!(
                "{} {name}: {result}; journalctl -u {name} says why",
                self.verb.as_str()
            ))),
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
