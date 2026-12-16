//! How commands run: the caller's, so each system keeps its own console.

use std::fs;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
use std::process::Command;

use crate::{Error, Note};

/// What a command is doing, for a progress screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Activity {
    /// Fetching the configuration. A runner can wait for the network and
    /// retry here: nothing destructive has run yet.
    Fetch,
    /// Partitioning, encrypting and mounting.
    Format,
    /// Sealing the key to the TPM2 or to Clevis.
    Seal,
    /// Binding the store.
    Mount,
    /// `nixos-install`.
    Install,
    /// Laying the configuration on the disk.
    Lay,
}

/// Runs the commands of a [`crate::Machine`]: through a pseudo-terminal, a
/// log or a screen, as the system likes.
pub trait Runner {
    /// The caller's own step type ([`crate::Step::Custom`]).
    type Extra;

    /// Run `argv`, failing on a non-zero exit.
    ///
    /// # Errors
    /// [`Error::Command`] when it cannot start or fails.
    fn run(&mut self, argv: &[String], activity: Activity) -> Result<(), Error>;

    /// Show a note.
    fn note(&mut self, note: &Note);

    /// Run the caller's own step.
    ///
    /// # Errors
    /// Whatever the step reports.
    fn custom(&mut self, step: &Self::Extra) -> Result<(), Error>;

    /// Run `argv` with `input` on stdin and stdout into `output`, made 0600
    /// and removed again on a failure.
    ///
    /// # Errors
    /// [`Error::Io`] for the files, [`Error::Command`] for the command.
    fn seal(
        &mut self,
        argv: &[String],
        input: &Path,
        output: &Path,
        activity: Activity,
    ) -> Result<(), Error> {
        let _ = activity;
        let line = argv.join(" ");
        let out = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(output)
            .map_err(Error::io(format!("creating {}", output.display())))?;
        let stdin =
            fs::File::open(input).map_err(Error::io(format!("opening {}", input.display())))?;
        let (exe, args) = argv
            .split_first()
            .ok_or_else(|| Error::Command(line.clone(), "empty command".into()))?;
        let status = Command::new(exe)
            .args(args)
            .stdin(stdin)
            .stdout(out)
            .status();
        match status {
            Ok(s) if s.success() => Ok(()),
            Ok(s) => {
                let _ = fs::remove_file(output);
                Err(Error::Command(line, s.to_string()))
            }
            Err(e) => {
                let _ = fs::remove_file(output);
                Err(Error::Command(line, e.to_string()))
            }
        }
    }
}

/// Who commits the configuration laid on the disk, and with what message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Committer {
    /// `user.name`.
    pub name: String,
    /// `user.email`.
    pub email: String,
    /// The commit's message.
    pub message: String,
}

impl Committer {
    /// `git commit` in `dest` as this committer, with no global config read.
    #[must_use]
    pub fn commit_argv(&self, dest: &Path) -> Vec<String> {
        vec![
            "git".into(),
            "-C".into(),
            dest.display().to_string(),
            "-c".into(),
            format!("user.name={}", self.name),
            "-c".into(),
            format!("user.email={}", self.email),
            "commit".into(),
            "-qm".into(),
            self.message.clone(),
        ]
    }
}
