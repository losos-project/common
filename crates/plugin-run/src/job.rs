//! Which plugins to run, from the command line.

use losos_plugin_host::{Code, LoadResult, Runtime, Trust};
use std::ffi::OsString;
use std::fmt;
use std::path::PathBuf;

/// The plugins of one directory, to be run once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Job {
    name: String,
    root: PathBuf,
    plugins: PathBuf,
}

/// The command line named something other than a job.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Usage;

impl fmt::Display for Usage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("usage: losos-plugin-run NAME TRUSTED-ROOT PLUGIN-DIRECTORY")
    }
}

impl std::error::Error for Usage {}

impl Job {
    /// The job that `arguments`, without the program's own name, ask for.
    ///
    /// # Errors
    /// There are more or fewer than three, or the name is not text.
    pub fn from_arguments(arguments: impl IntoIterator<Item = OsString>) -> Result<Job, Usage> {
        let mut arguments = arguments.into_iter();
        let mut next = || arguments.next().ok_or(Usage);
        let (name, root, plugins) = (next()?, next()?, next()?);
        if arguments.next().is_some() {
            return Err(Usage);
        }
        Ok(Job {
            name: name.into_string().map_err(|_| Usage)?,
            root: root.into(),
            plugins: plugins.into(),
        })
    }

    /// Loads the plugins and runs their start timers. Whether all ended well.
    ///
    /// # Errors
    /// The first plugin that is not sealed under the trusted root, or does
    /// not parse or compile. Then none of them runs.
    pub fn run(&self) -> LoadResult<bool> {
        let environment = |name: &str| std::env::var(name).ok();
        let trust = Trust::sealed(&self.root);
        // The code runs once, and a service with root's rights should not need
        // memory that it can write and then run.
        let plugins = Runtime::load_as(
            Code::Interpreted,
            &self.plugins,
            &trust,
            &environment,
            &self.name,
        )?;
        Ok(plugins.run_start())
    }
}
