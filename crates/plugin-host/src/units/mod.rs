//! The `units` import: transient systemd units under the manifest's prefix,
//! running programs the manifest lists.
//!
//! The host writes the `systemd-run` line itself. A plugin chooses the
//! name, program, arguments, environment and a few properties; never who
//! the unit runs as, nor an `ExecStart=` of its own.

mod systemd;

use crate::files::Files;
use crate::manifest::{FileRoot, Units};
use crate::wit::Error;
use crate::wit::units::Spec;

/// A plugin's `units` grant, and the roots a log file must lie in.
#[derive(Debug, Clone, Copy)]
pub struct UnitGrant<'a> {
    pub units: Option<&'a Units>,
    pub roots: &'a [FileRoot],
}

impl<'a> UnitGrant<'a> {
    /// Properties the host keeps for itself.
    fn forbidden_property(key: &str) -> bool {
        key.starts_with("Exec")
            || matches!(
                key,
                "User"
                    | "Group"
                    | "DynamicUser"
                    | "SupplementaryGroups"
                    | "AmbientCapabilities"
                    | "CapabilityBoundingSet"
                    | "PAMName"
                    | "RootDirectory"
                    | "RootImage"
                    | "BindPaths"
                    | "BindReadOnlyPaths"
                    | "LoadCredential"
                    | "LoadCredentialEncrypted"
                    | "SetCredential"
                    | "StandardOutput"
                    | "StandardError"
                    | "StandardInput"
            )
    }

    /// The grant, after `name` is checked against its prefix.
    fn checked(&self, name: &str) -> Result<&'a Units, Error> {
        let units = self
            .units
            .ok_or_else(|| Error::Denied("the manifest grants no units".to_string()))?;
        let rest = name.strip_prefix(&units.prefix).unwrap_or("");
        if rest.is_empty()
            || name.len() > 200
            || !name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_.@".contains(&b))
            || name.ends_with(".service")
        {
            return Err(Error::Denied(format!(
                "{name} is not a unit name under {}",
                units.prefix
            )));
        }
        Ok(units)
    }

    /// The `systemd-run` arguments for `spec`, every option before the
    /// program, or why not.
    ///
    /// # Errors
    /// [`Error::Denied`] for anything the grant does not cover.
    pub fn launch_args(&self, spec: &Spec) -> Result<Vec<String>, Error> {
        let units = self.checked(&spec.name)?;
        let program = spec
            .argv
            .first()
            .ok_or_else(|| Error::Denied("a unit needs a program".to_string()))?;
        if !units.programs.iter().any(|p| p == program) {
            return Err(Error::Denied(format!(
                "{program} is not on the manifest's units list"
            )));
        }
        let mut args = vec![
            format!("--unit={}", spec.name),
            format!("--description=losos {}", spec.name),
            // A bare program is resolved against the host's PATH, and the
            // unit runs with that PATH too.
            "--setenv=PATH".to_string(),
        ];
        for prop in &spec.properties {
            let (key, value) = prop
                .split_once('=')
                .ok_or_else(|| Error::Denied(format!("{prop:?} is not Key=Value")))?;
            if UnitGrant::forbidden_property(key)
                || !key.bytes().all(|b| b.is_ascii_alphanumeric())
                || value.contains('\n')
            {
                return Err(Error::Denied(format!("{key}= is the host's to set")));
            }
            args.push(format!("--property={prop}"));
        }
        for (k, v) in &spec.env {
            if k.is_empty()
                || k == "PATH"
                || k.starts_with("LD_")
                || !k.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
                || v.contains('\n')
            {
                return Err(Error::Denied(format!("{k} cannot be set for a unit")));
            }
            args.push(format!("--setenv={k}={v}"));
        }
        if let Some(log) = &spec.log {
            let allowed = Files(self.roots).resolve(log, true)?;
            let log = allowed.path.display();
            args.push(format!("--property=StandardOutput=append:{log}"));
            args.push(format!("--property=StandardError=append:{log}"));
        }
        if spec.argv.iter().any(|a| a.contains('\0')) {
            return Err(Error::Denied("an argument holds a NUL".to_string()));
        }
        args.extend(spec.argv.iter().cloned());
        Ok(args)
    }
}
