//! Asking `LosOS` Desktop's keeper to change a machine: `org.losos.Machines`
//! on the system bus, which asks polkit about whoever calls.

use std::{fs::File, time::Duration};

use zbus::{
    blocking::{Connection, Proxy, proxy::Builder},
    proxy::MethodFlags,
    zvariant::{DynamicDeserialize, DynamicType, Fd},
};

use crate::{Error, Result};

/// The keeper, over a connection of this program's own.
#[derive(Clone, Debug)]
pub struct Keeper {
    machines: Proxy<'static>,
    disks: Proxy<'static>,
}

impl Keeper {
    /// The keeper of this computer, which starts when it is first asked.
    ///
    /// # Errors
    /// There is no system bus.
    pub fn open() -> Result<Keeper> {
        let bus = Connection::system()?;
        let proxy = |interface| -> Result<Proxy<'static>> {
            Ok(Builder::new(&bus)
                .destination("org.losos.Machines")?
                .path("/org/losos/Machines")?
                .interface(interface)?
                // It has none, and asking for them would start it.
                .cache_properties(zbus::proxy::CacheProperties::No)
                .build()?)
        };
        Ok(Keeper {
            machines: proxy("org.losos.Machines")?,
            disks: proxy("org.losos.Machines.Disks")?,
        })
    }

    /// Keeps `definition`, in place of the machine's one before. A person is
    /// asked for a password when it has a new part of the computer.
    ///
    /// # Errors
    /// The keeper refuses it, or the person does.
    pub fn define(&self, definition: &str) -> Result<()> {
        Keeper::ask(&self.machines, "Define", &definition)
    }

    /// Removes a machine that does not run. Its disks stay.
    ///
    /// # Errors
    /// It runs, or there is none.
    pub fn remove(&self, name: &str) -> Result<()> {
        Keeper::ask(&self.machines, "Remove", &name)
    }

    /// Starts a machine, unless it runs.
    ///
    /// # Errors
    /// There is none, or it does not start.
    pub fn start(&self, name: &str) -> Result<()> {
        Keeper::ask(&self.machines, "Start", &name)
    }

    /// Asks a machine to shut down, as its power button would.
    ///
    /// # Errors
    /// It does not run.
    pub fn shut_down(&self, name: &str) -> Result<()> {
        Keeper::ask(&self.machines, "ShutDown", &name)
    }

    /// Turns a machine off at once, without asking it.
    ///
    /// # Errors
    /// The keeper refuses.
    pub fn power_off(&self, name: &str) -> Result<()> {
        Keeper::ask(&self.machines, "PowerOff", &name)
    }

    /// Has a machine start with the computer, or not.
    ///
    /// # Errors
    /// There is none.
    pub fn set_autostart(&self, name: &str, wanted: bool) -> Result<()> {
        Keeper::ask(&self.machines, "SetAutostart", &(name, wanted))
    }

    /// Has the guest agent in a machine do `command`, for at most `patience`.
    ///
    /// # Errors
    /// There is no agent, or it has not answered in time.
    pub fn agent(&self, name: &str, command: &str, patience: Duration) -> Result<String> {
        let seconds = u32::try_from(patience.as_secs()).unwrap_or(u32::MAX);
        Keeper::ask(&self.machines, "Agent", &(name, command, seconds))
    }

    /// Whether a running machine is `running`, `paused` or `suspended`, and
    /// whether the guest agent in it has started.
    ///
    /// # Errors
    /// It does not run.
    pub fn status(&self, name: &str) -> Result<(String, bool)> {
        Keeper::ask(&self.machines, "Status", &name)
    }

    /// The SPICE socket of a machine's screen, which this account may use
    /// until the machine is off.
    ///
    /// # Errors
    /// It does not run, or has no screen.
    pub fn screen(&self, name: &str) -> Result<String> {
        Keeper::ask(&self.machines, "Screen", &name)
    }

    /// The addresses a machine has on its network.
    ///
    /// # Errors
    /// There is none, or they are not known.
    pub fn addresses(&self, name: &str) -> Result<Vec<String>> {
        Keeper::ask(&self.machines, "Addresses", &name)
    }

    /// The machines' disks, and how many bytes each takes up.
    ///
    /// # Errors
    /// The keeper refuses.
    pub fn disks(&self) -> Result<Vec<(String, u64)>> {
        Keeper::ask(&self.disks, "List", &())
    }

    /// Makes a disk of `bytes`, over the disk `under`, whose name and format
    /// it is given, if there is one.
    ///
    /// # Errors
    /// There is one of that name already, or none to lay it over.
    pub fn create_disk(&self, name: &str, bytes: u64, under: Option<(&str, &str)>) -> Result<()> {
        let (under, format) = under.unwrap_or_default();
        Keeper::ask(&self.disks, "Create", &(name, bytes, under, format))
    }

    /// Makes a disk from what is in `image`, byte for byte.
    ///
    /// # Errors
    /// There is one of that name already, or the copy failed.
    pub fn import_disk(&self, name: &str, image: &File) -> Result<()> {
        Keeper::ask(&self.disks, "Import", &(name, Fd::from(image)))
    }

    /// Deletes a disk that no machine has.
    ///
    /// # Errors
    /// One has it, or there is none.
    pub fn delete_disk(&self, name: &str) -> Result<()> {
        Keeper::ask(&self.disks, "Delete", &name)
    }

    fn ask<Asked, Answer>(of: &Proxy<'static>, method: &str, asked: &Asked) -> Result<Answer>
    where
        Asked: serde::Serialize + DynamicType,
        Answer: for<'d> DynamicDeserialize<'d>,
    {
        let flags = MethodFlags::AllowInteractiveAuth.into();
        of.call_with_flags(method.to_owned(), flags, asked)?
            .ok_or_else(|| Error::Keeper("it did not answer".to_owned()))
    }
}
