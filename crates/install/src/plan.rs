//! The planner: options and the disks become an ordered plan.

use std::path::Path;

use crate::{Format, Lsblk, Note, Options, Paths, Plan, Refusal, Step, Unlock, UnlockKind, Until};

impl<X: Clone> Options<X> {
    /// The ordered steps of this install over the disks `lsblk` lists.
    /// Every refusal happens here, before any step runs.
    ///
    /// # Errors
    /// A [`Refusal`] saying which option cannot make an install.
    pub fn plan(&self, lsblk: &Lsblk) -> Result<Plan<X>, Refusal> {
        let drives = self.drives.resolve(lsblk)?;
        let policy = self.unlock.policy()?;
        let flake_format = matches!(self.format, Format::Flake(_));
        let flake_system = self.until == Until::Installed && self.system.needs_config();
        if self.config.is_none() && (flake_format || flake_system) {
            return Err(Refusal::NoConfig);
        }
        let keyfile = self.unlock == Unlock::Keyfile;
        let p = &self.paths;
        let mut s = vec![
            Step::Note(Note::Drives(drives)),
            Step::Note(Note::Unlock(self.unlock.kind())),
        ];
        if keyfile {
            s.push(Step::Note(Note::KeyOnBootPartition));
        }
        // The volume's passwordFile in every mode, so it exists before disko.
        s.push(Step::EnsureKeyfile(p.keyfile.clone()));
        if let Some(config) = &self.config {
            s.push(Step::FetchConfig(config.clone(), self.work.clone()));
        }
        if let Some(target) = &self.target {
            let path = match (target.path.is_relative(), &self.config) {
                (false, _) => target.path.clone(),
                (true, Some(_)) => self.work.join(&target.path),
                (true, None) => return Err(Refusal::RelativeTarget),
            };
            s.push(Step::WriteFile(path, target.text.clone()));
        }
        s.extend(self.before_format.iter().cloned().map(Step::Custom));
        s.push(Step::Format(self.format.clone(), self.work.clone()));
        // Against the fresh header, before anything slow: a chip or a server
        // that cannot seal fails the run in seconds.
        match (&self.unlock.kind(), policy) {
            (UnlockKind::Tpm, _) => {
                s.push(Step::EnrollTpm(p.luks_device.clone(), p.keyfile.clone()));
            }
            (UnlockKind::Clevis, Some(policy)) => {
                s.push(Step::SealClevis(p.keyfile.clone(), p.jwe.clone(), policy));
            }
            _ => {}
        }
        if self.until == Until::Formatted {
            s.push(Step::Note(Note::Stopped(Until::Formatted)));
            return Ok(Plan(s));
        }
        // disko mounts only its own devices; without this the store would
        // be written to the tmpfs root and the first boot finds none.
        s.push(Step::BindMount(p.store.0.clone(), p.store.1.clone()));
        if self.until == Until::Mounted {
            s.push(Step::Note(Note::Stopped(Until::Mounted)));
            return Ok(Plan(s));
        }
        s.extend(self.secrets());
        s.push(Step::Install(
            self.system.clone(),
            self.work.clone(),
            p.mount.clone(),
        ));
        if self.config.is_some() {
            s.push(Step::LayConfig(self.work.clone(), p.config.clone()));
        }
        s.extend(self.after_install.iter().cloned().map(Step::Custom));
        if keyfile {
            s.push(Step::Note(Note::KeyOnBootPartition));
        }
        s.push(Step::Note(Note::Done));
        Ok(Plan(s))
    }

    /// The key copies, before the install. The initrd's copy (the key file,
    /// or the JWE with Clevis) goes into the target's `/etc/keys` only
    /// when the initrd carries it: on the TPM2 path that copy is what would
    /// put the key on the unencrypted ESP. The volume keeps every one.
    fn secrets(&self) -> Vec<Step<X>> {
        let p = &self.paths;
        let into = |dir: &Path, src: &Path| {
            Step::CopySecret(src.to_path_buf(), dir.join(Paths::name_of(src)))
        };
        let carried = match self.unlock {
            Unlock::Keyfile => Some(&p.keyfile),
            Unlock::Clevis(_) => Some(&p.jwe),
            Unlock::Tpm => None,
        };
        let mut s: Vec<Step<X>> = carried
            .into_iter()
            .map(|src| into(&p.initrd_keys, src))
            .collect();
        // The volume's copy of the key file is the recovery slot a resize
        // or a re-enrolment opens the volume with.
        s.push(into(&p.persist_keys, &p.keyfile));
        if let Some(jwe) = carried.filter(|_| matches!(self.unlock, Unlock::Clevis(_))) {
            s.push(into(&p.persist_keys, jwe));
        }
        s.extend(
            self.persist_secrets
                .iter()
                .map(|src| into(&p.persist_keys, src)),
        );
        s
    }
}
