//! The real [`Install`]: files here, every command through the caller's
//! [`Runner`].

use std::fs;
use std::path::{Path, PathBuf};

use crate::runner::Committer;
use crate::{ClevisPolicy, Config, Error, Format, Install, Keyfile, Note, System};

pub use crate::runner::{Activity, Runner};

/// The production installer over a [`Runner`]. Every command is an
/// argument list, never a shell string, so no path can be misquoted.
#[derive(Debug, Clone)]
pub struct Machine<R> {
    /// Runs the commands and shows the notes.
    pub runner: R,
    /// The random source for a new key file, `/dev/urandom`.
    pub entropy: PathBuf,
    /// Who commits the laid configuration.
    pub committer: Committer,
}

impl<R: Runner> Machine<R> {
    /// Run `argv` through the runner.
    fn run(&mut self, activity: Activity, argv: &[&str]) -> Result<(), Error> {
        let argv: Vec<String> = argv.iter().map(ToString::to_string).collect();
        self.runner.run(&argv, activity)
    }

    /// Remove a directory tree if it is there.
    fn clear(path: &Path) -> Result<(), Error> {
        if path.exists() {
            fs::remove_dir_all(path).map_err(Error::io(format!("removing {}", path.display())))?;
        }
        Ok(())
    }
}

impl<R: Runner> Install<R::Extra> for Machine<R> {
    fn note(&mut self, note: &Note) {
        self.runner.note(note);
    }

    fn ensure_keyfile(&mut self, path: &Path) -> Result<(), Error> {
        let mut entropy = fs::File::open(&self.entropy)
            .map_err(Error::io(format!("opening {}", self.entropy.display())))?;
        Keyfile::create(path, &mut entropy).map(drop)
    }

    /// Nix shows a flake only its tracked files, so with `.git` kept the
    /// per-machine file written afterwards would be invisible and the
    /// build would fall back to the default disks: the wrong disk.
    fn fetch_config(&mut self, config: &Config, work: &Path) -> Result<(), Error> {
        Machine::<R>::clear(work)?;
        self.runner.run(&config.argv(work), Activity::Fetch)?;
        Machine::<R>::clear(&work.join(".git"))
    }

    fn write_file(&mut self, path: &Path, text: &str) -> Result<(), Error> {
        let what = || format!("writing {}", path.display());
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).map_err(Error::io(what()))?;
        }
        let mut tmp = path.as_os_str().to_owned();
        tmp.push(".tmp");
        fs::write(&tmp, text).map_err(Error::io(what()))?;
        fs::rename(&tmp, path).map_err(Error::io(what()))
    }

    fn format(&mut self, format: &Format, work: &Path) -> Result<(), Error> {
        self.runner.run(&format.argv(work), Activity::Format)
    }

    /// `--tpm2-pcrs=` binds to no PCRs on purpose: a system that updates its
    /// firmware, loader and kernel unattended would otherwise lock its
    /// owner out at the first update. The disk alone stays unreadable.
    fn enroll_tpm(&mut self, device: &Path, keyfile: &Path) -> Result<(), Error> {
        let unlock = format!("--unlock-key-file={}", keyfile.display());
        let device = device.display().to_string();
        self.run(
            Activity::Seal,
            &[
                "systemd-cryptenroll",
                "--tpm2-device=auto",
                "--tpm2-pcrs=",
                &unlock,
                &device,
            ],
        )
    }

    /// The key goes in on stdin and the JWE comes out on stdout, so the key
    /// is never an argument. `-y` answers only the TPM2 pin's question.
    fn seal_clevis(
        &mut self,
        keyfile: &Path,
        jwe: &Path,
        policy: &ClevisPolicy,
    ) -> Result<(), Error> {
        if let Some(dir) = jwe.parent() {
            Keyfile::private_dir(dir)?;
        }
        let argv: Vec<String> = ["clevis", "encrypt", "sss", &policy.0, "-y"]
            .iter()
            .map(ToString::to_string)
            .collect();
        self.runner.seal(&argv, keyfile, jwe, Activity::Seal)
    }

    fn bind_mount(&mut self, src: &Path, dst: &Path) -> Result<(), Error> {
        for dir in [src, dst] {
            fs::create_dir_all(dir).map_err(Error::io(format!("making {}", dir.display())))?;
        }
        let (src, dst) = (src.display().to_string(), dst.display().to_string());
        self.run(Activity::Mount, &["mount", "--bind", &src, &dst])
    }

    fn copy_secret(&mut self, src: &Path, dst: &Path) -> Result<(), Error> {
        Keyfile::copy(src, dst)
    }

    fn install(&mut self, system: &System, work: &Path, mount: &Path) -> Result<(), Error> {
        self.runner
            .run(&system.argv(work, mount), Activity::Install)
    }

    /// A git repository with one commit, so a rebuild from
    /// `git+file:///etc/nixos` has something to track.
    fn lay_config(&mut self, work: &Path, dest: &Path) -> Result<(), Error> {
        if let Some(dir) = dest.parent() {
            fs::create_dir_all(dir).map_err(Error::io(format!("making {}", dir.display())))?;
        }
        Machine::<R>::clear(dest)?;
        let (w, d) = (work.display().to_string(), dest.display().to_string());
        self.run(Activity::Lay, &["cp", "-a", &w, &d])?;
        self.run(Activity::Lay, &["chmod", "-R", "u+w", &d])?;
        self.run(Activity::Lay, &["git", "-C", &d, "init", "-q"])?;
        self.run(Activity::Lay, &["git", "-C", &d, "add", "-A"])?;
        let argv = self.committer.commit_argv(dest);
        self.runner.run(&argv, Activity::Lay)
    }

    fn custom(&mut self, step: &R::Extra) -> Result<(), Error> {
        self.runner.custom(step)
    }
}
