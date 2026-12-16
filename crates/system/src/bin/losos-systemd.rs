//! The daemon: `losos-systemd [--install UNIT] [--reboot UNIT]`.
//!
//! The units are the ones an update starts; the defaults are
//! systemd-sysupdate's, which Desktop uses. A system that updates another
//! way names its own.

use std::process::ExitCode;

use losos_system::{Daemon, Unit, UpdateUnits};

fn main() -> ExitCode {
    let mut install = "systemd-sysupdate.service".to_owned();
    let mut reboot = "systemd-sysupdate-reboot.service".to_owned();
    let mut args = std::env::args().skip(1);
    while let Some(flag) = args.next() {
        let value = args.next().unwrap_or_default();
        match flag.as_str() {
            "--install" => install = value,
            "--reboot" => reboot = value,
            _ => {
                eprintln!("<3>{flag:?} is not an option");
                return ExitCode::FAILURE;
            }
        }
    }
    let units = Unit::parse(&install)
        .and_then(|install| Unit::parse(&reboot).map(|reboot| UpdateUnits { install, reboot }));
    match units
        .map_err(losos_system::Failure::new)
        .and_then(|u| Daemon::new(u).serve())
    {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            eprintln!("<3>{failure}");
            ExitCode::FAILURE
        }
    }
}
