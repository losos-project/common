//! `cargo losos-rules --bare`: the proof behind rule 8. Every `no_std`
//! library is built for a target that has core and alloc and no std, so a
//! dependency that links std fails here.

use std::process::Command;

use anyhow::{Context, Result, bail};

use crate::member::Member;
use crate::workspace::Workspace;

/// The build of every crate that has to do without std.
pub(crate) struct BareBuild {
    names: Vec<String>,
}

impl BareBuild {
    /// The `no_std` libraries whose manifest names no std dependency. A
    /// library that `is_no_std` denies is the `no-std` rule's finding.
    pub(crate) fn of(workspace: &Workspace, is_no_std: impl Fn(&Member) -> bool) -> BareBuild {
        let names = workspace
            .packages()
            .iter()
            .filter(|member| {
                member.has_library()
                    && member.std_reason().is_none()
                    && member.std_link().is_none()
                    && is_no_std(member)
            })
            .map(|member| member.name().to_owned())
            .collect();
        BareBuild { names }
    }

    /// The arguments after `cargo`.
    pub(crate) fn arguments(&self) -> Vec<String> {
        let fixed = "check --lib --no-default-features --target wasm32v1-none";
        let mut arguments: Vec<String> = fixed.split(' ').map(str::to_owned).collect();
        for name in &self.names {
            arguments.extend(["-p".to_owned(), name.clone()]);
        }
        arguments
    }

    pub(crate) fn run(&self) -> Result<()> {
        if self.names.is_empty() {
            println!("cargo losos-rules: no no_std crate to build");
            return Ok(());
        }
        let status = Command::new(Workspace::cargo())
            .args(self.arguments())
            .status()
            .context("cannot run `cargo check`")?;
        if !status.success() {
            bail!(
                "a no_std crate does not build without std. Take the dependency with \
                 default-features = false, or name it under [package.metadata.losos] as \
                 `std-dependency = \"which, and why\"`"
            );
        }
        println!(
            "cargo losos-rules: {} crates build without std",
            self.names.len()
        );
        Ok(())
    }
}
