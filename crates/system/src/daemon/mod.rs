//! The service half: the daemon on the system bus, as its own account.
//!
//! Every method asks polkit about its caller first, and only then acts,
//! through systemd. polkit answers questions about a subject only to that
//! subject's own user, to root and to the owner an action names
//! (`org.freedesktop.policykit.owner`); the polkit file names the
//! daemon's account as the owner of every action, which is what lets an
//! unprivileged daemon ask about other people's processes.
//!
//! The bus starts it on the first call, and it leaves after a minute with
//! nothing to do.

mod activity;
mod caller;
mod job;
mod log;
mod service;

use std::{sync::Arc, thread};

use activity::{Activity, Timing};
use log::Log;
use service::System;
pub use service::UpdateUnits;

use crate::{Endpoint, Failure};

/// The daemon, ready to serve.
pub struct Daemon {
    update: UpdateUnits,
}

impl Daemon {
    /// A daemon that updates by starting these units.
    #[must_use]
    pub const fn new(update: UpdateUnits) -> Self {
        Self { update }
    }

    /// Serves until it has had nothing to do for a minute.
    ///
    /// # Errors
    ///
    /// The system bus cannot be reached, or the name is taken.
    pub fn serve(self) -> Result<(), Failure> {
        let activity = Arc::new(Activity::new());
        let name = Endpoint::Name.as_str();
        let system = System {
            activity: Arc::clone(&activity),
            update: self.update,
        };
        let connection = zbus::blocking::connection::Builder::system()
            .and_then(|builder| builder.name(name))
            .and_then(|builder| builder.serve_at(Endpoint::Path.as_str(), system))
            .and_then(zbus::blocking::connection::Builder::build)
            .map_err(|error| Failure::new(format!("cannot serve {name}: {error}")))?;
        Log::Info.line(&format!("serving {name}"));
        // zbus answers calls on its own thread; this one only decides when
        // to leave. The name goes first, so the bus starts a new daemon for
        // any call after, and the calls already here finish.
        while activity.idle_for() < Timing::Idle.duration() {
            thread::sleep(Timing::Check.duration());
        }
        connection
            .release_name(name)
            .map_err(|error| Failure::new(format!("cannot release {name}: {error}")))?;
        while activity.busy() {
            thread::sleep(Timing::Check.duration());
        }
        Log::Info.line("idle, leaving");
        Ok(())
    }
}
