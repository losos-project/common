//! `exec` and `units`.

use super::HostState;
use crate::exec::Runner;
use crate::units::UnitGrant;
use crate::wit::Error;
use crate::wit::{exec, units};

impl HostState {
    fn unit_grant(&self) -> UnitGrant<'_> {
        let m = &self.plugin.manifest;
        UnitGrant {
            units: m.units.as_ref(),
            roots: &m.files,
        }
    }
}

impl exec::Host for HostState {
    fn run(&mut self, command: exec::Command) -> wasmtime::Result<Result<exec::Output, Error>> {
        let m = &self.plugin.manifest;
        let runner = Runner {
            rules: &m.exec,
            roots: &m.files,
        };
        let r = runner.run(&command, self.deadline);
        Ok(self.noted("exec.run", r))
    }
}

impl units::Host for HostState {
    fn start(&mut self, spec: units::Spec) -> wasmtime::Result<Result<(), Error>> {
        Ok(self.noted("units.start", self.unit_grant().start(&spec)))
    }

    fn state(&mut self, name: String) -> wasmtime::Result<Result<units::UnitState, Error>> {
        Ok(self.noted("units.state", self.unit_grant().state(&name)))
    }

    fn stop(&mut self, name: String) -> wasmtime::Result<Result<(), Error>> {
        Ok(self.noted("units.stop", self.unit_grant().stop(&name)))
    }
}
