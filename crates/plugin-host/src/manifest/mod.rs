//! A plugin's manifest: `<name>.json` beside `<name>.wasm`.
//!
//! The manifest is the plugin's whole grant: the routes it answers and every
//! resource its imports may touch. It sits in the same read-only directory
//! as the component, so it is as trusted as the code it grants.

mod checks;
mod expand;
mod raw;
mod routes;
mod rules;
mod types;

pub use expand::{Env, Expand};
pub use rules::Rules;
pub use types::{Access, ExecRule, FileRoot, Limits, Route, Timer, Units};

use crate::error::{LoadError, LoadResult};
use raw::{Raw, RawExec, RawFileRoot, RawUnits};
use std::collections::BTreeMap;

/// A manifest with its `${VAR}`s filled in and its rules checked. An entry
/// that expands to nothing is dropped; a `${VAR}` with no default whose
/// variable is unset refuses the plugin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
    pub name: String,
    pub description: String,
    pub routes: Vec<Route>,
    pub files: Vec<FileRoot>,
    pub exec: Vec<ExecRule>,
    pub units: Option<Units>,
    pub http: Vec<String>,
    pub locks: Vec<String>,
    pub timers: Vec<Timer>,
    pub dispatch: bool,
    pub limits: Limits,
    pub config: BTreeMap<String, String>,
}

impl Manifest {
    /// The `config` key the host answers with its own name.
    #[must_use]
    pub fn host_name_key() -> &'static str {
        "host-name"
    }

    /// Parse `json`, expand it against `env` and check every rule. `stem`
    /// is the file name it was found under, which must be its `name`.
    ///
    /// # Errors
    /// Says which rule the manifest breaks.
    pub fn parse(json: &[u8], stem: &str, env: Env<'_>) -> LoadResult<Manifest> {
        let raw: Raw = serde_json::from_slice(json)
            .map_err(|e| LoadError::new(format!("the manifest is not valid: {e}")))?;
        if !Rules::is_name(&raw.name) {
            return Err(LoadError::new(format!(
                "{:?} is not a plugin name",
                raw.name
            )));
        }
        if raw.name != stem {
            return Err(LoadError::new(format!(
                "the manifest names {:?} but sits beside {stem}.wasm",
                raw.name
            )));
        }
        Manifest::check_rest(&raw)?;
        let expand = Expand(env);
        let mut config = BTreeMap::new();
        for (k, v) in raw.config {
            config.insert(k, expand.string(&v)?);
        }
        Ok(Manifest {
            routes: Manifest::routes(raw.routes)?,
            files: Manifest::files(raw.files, &expand)?,
            exec: Manifest::exec(raw.exec, &expand)?,
            units: raw.units.map(|u| Manifest::units(u, &expand)).transpose()?,
            http: Manifest::http(raw.http, &expand)?,
            name: raw.name,
            description: raw.description,
            locks: raw.locks,
            timers: raw.timers,
            dispatch: raw.dispatch,
            limits: raw.limits,
            config,
        })
    }

    fn files(raw: Vec<RawFileRoot>, expand: &Expand<'_>) -> LoadResult<Vec<FileRoot>> {
        let mut files = Vec::new();
        for f in raw {
            let path = expand.string(&f.path)?;
            if path.is_empty() {
                continue;
            }
            if !Rules::is_clean_path(&path) {
                return Err(LoadError::new(format!(
                    "file root {path:?} is not a clean absolute path"
                )));
            }
            if path.split('/').filter(|s| !s.is_empty()).count() < 2 {
                return Err(LoadError::new(format!(
                    "file root {path:?} is too close to /"
                )));
            }
            files.push(FileRoot {
                path,
                access: f.access,
                chown: f.chown,
            });
        }
        Ok(files)
    }

    fn exec(raw: Vec<RawExec>, expand: &Expand<'_>) -> LoadResult<Vec<ExecRule>> {
        let mut exec = Vec::new();
        for e in raw {
            let (program, uids) = match e {
                RawExec::Name(p) => (p, Vec::new()),
                RawExec::Rule { program, uids } => (program, uids),
            };
            let program = expand.string(&program)?;
            if program.is_empty() {
                continue;
            }
            Rules::program(&program)?;
            exec.push(ExecRule { program, uids });
        }
        Ok(exec)
    }

    fn units(raw: RawUnits, expand: &Expand<'_>) -> LoadResult<Units> {
        if !Rules::is_unit_prefix(&raw.prefix) {
            return Err(LoadError::new(format!(
                "units prefix {:?} must be losos-…-",
                raw.prefix
            )));
        }
        let mut programs = Vec::new();
        for p in raw.programs {
            let p = expand.string(&p)?;
            if p.is_empty() {
                continue;
            }
            Rules::program(&p)?;
            programs.push(p);
        }
        Ok(Units {
            prefix: raw.prefix,
            programs,
        })
    }

    fn http(raw: Vec<String>, expand: &Expand<'_>) -> LoadResult<Vec<String>> {
        let mut http = Vec::new();
        for h in raw {
            let h = expand.string(&h)?;
            if h.is_empty() {
                continue;
            }
            Rules::endpoint(&h)?;
            http.push(h);
        }
        Ok(http)
    }
}
