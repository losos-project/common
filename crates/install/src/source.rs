//! Where the system comes from: the configuration, the disk layout and the
//! system itself.

use std::path::{Path, PathBuf};

/// The configuration (a flake) the install starts from, put in the work
/// directory, which the per-machine file is written into.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Config {
    /// `git clone --depth 1` of `url`, on `branch` or the default one.
    Clone {
        /// The repository.
        url: String,
        /// The branch, such as a release channel; `None` for the default.
        branch: Option<String>,
    },
    /// A copy of a directory, such as one the offline medium carries.
    Copy(PathBuf),
}

/// How the disks are partitioned, formatted and mounted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Format {
    /// `disko --mode destroy,format,mount --yes-wipe-all-disks --flake
    /// <work>#<attr>`: the layout of that configuration. The flag answers
    /// the prompt an unattended run would read EOF from.
    Flake(String),
    /// A prebuilt disko script, such as `config.system.build.diskoScript`.
    Script(PathBuf),
}

/// What `nixos-install` installs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum System {
    /// `--flake <work>#<attr>`, with `--option NAME VALUE` pairs (a
    /// substituter, `fallback false`).
    Flake(String, Vec<(String, String)>),
    /// `--system <path>`: a closure already in the medium's store, offline.
    Closure(PathBuf),
}

impl Format {
    /// The command line, with `work` the configuration's directory.
    #[must_use]
    pub fn argv(&self, work: &Path) -> Vec<String> {
        match self {
            Format::Flake(attr) => [
                "disko",
                "--mode",
                "destroy,format,mount",
                "--yes-wipe-all-disks",
                "--flake",
            ]
            .iter()
            .map(ToString::to_string)
            .chain([format!("{}#{attr}", work.display())])
            .collect(),
            Format::Script(script) => vec![script.display().to_string()],
        }
    }
}

impl System {
    /// The command line, installing into `mount`, with `work` the
    /// configuration's directory. No root password: the system has none.
    #[must_use]
    pub fn argv(&self, work: &Path, mount: &Path) -> Vec<String> {
        let mut argv: Vec<String> = ["nixos-install", "--no-root-passwd", "--root"]
            .iter()
            .map(ToString::to_string)
            .collect();
        argv.push(mount.display().to_string());
        match self {
            System::Flake(attr, options) => {
                argv.push("--flake".into());
                argv.push(format!("{}#{attr}", work.display()));
                for (name, value) in options {
                    argv.extend(["--option".into(), name.clone(), value.clone()]);
                }
            }
            System::Closure(path) => {
                argv.push("--system".into());
                argv.push(path.display().to_string());
            }
        }
        argv
    }

    /// Whether installing needs the configuration's directory.
    #[must_use]
    pub fn needs_config(&self) -> bool {
        matches!(self, System::Flake(..))
    }
}

impl Config {
    /// The command line that puts the configuration in `work`.
    #[must_use]
    pub fn argv(&self, work: &Path) -> Vec<String> {
        let work = work.display().to_string();
        match self {
            Config::Clone { url, branch } => {
                let mut argv: Vec<String> = ["git", "clone", "--depth", "1"]
                    .iter()
                    .map(ToString::to_string)
                    .collect();
                if let Some(b) = branch {
                    argv.extend(["--branch".into(), b.clone()]);
                }
                argv.extend([url.clone(), work]);
                argv
            }
            Config::Copy(from) => vec!["cp".into(), "-a".into(), from.display().to_string(), work],
        }
    }
}
