//! The real installer's command lines, through a runner that records them.

use std::path::Path;

use losos_install_core::{
    Activity, Committer, Config, Error, Format, Install, Machine, Note, Runner, System, Unlock,
};

#[derive(Default)]
struct Record {
    runs: Vec<(Activity, String)>,
    notes: Vec<Note>,
    custom: Vec<String>,
}

impl Runner for Record {
    type Extra = String;
    fn run(&mut self, argv: &[String], activity: Activity) -> Result<(), Error> {
        self.runs.push((activity, argv.join(" ")));
        Ok(())
    }
    fn note(&mut self, note: &Note) {
        self.notes.push(note.clone());
    }
    fn custom(&mut self, step: &String) -> Result<(), Error> {
        self.custom.push(step.clone());
        Ok(())
    }
}

/// Runs each command for real.
struct Shell;
impl Runner for Shell {
    type Extra = ();
    fn run(&mut self, argv: &[String], _: Activity) -> Result<(), Error> {
        let ok = std::process::Command::new(&argv[0])
            .args(&argv[1..])
            .status()
            .unwrap();
        assert!(ok.success());
        Ok(())
    }
    fn note(&mut self, _: &Note) {}
    fn custom(&mut self, (): &()) -> Result<(), Error> {
        Ok(())
    }
}

fn machine() -> Machine<Record> {
    Machine {
        runner: Record::default(),
        entropy: "/dev/urandom".into(),
        committer: Committer {
            name: "installer".into(),
            email: "installer@local".into(),
            message: "install".into(),
        },
    }
}

#[test]
fn enrolment_binds_to_no_pcrs_and_never_prompts() {
    let mut m = machine();
    m.enroll_tpm(Path::new("/dev/vg/persist"), Path::new("/k"))
        .unwrap();
    assert_eq!(
        m.runner.runs,
        vec![(
            Activity::Seal,
            "systemd-cryptenroll --tpm2-device=auto --tpm2-pcrs= --unlock-key-file=/k /dev/vg/persist".into()
        )]
    );
}

#[test]
fn disko_answers_its_own_prompt_and_nixos_install_sets_no_root_password() {
    let work = Path::new("/tmp/flake");
    assert_eq!(
        Format::Flake("install".into()).argv(work).join(" "),
        "disko --mode destroy,format,mount --yes-wipe-all-disks --flake /tmp/flake#install"
    );
    let substituter = vec![(
        "extra-substituters".to_string(),
        "http://127.0.0.1:8787".to_string(),
    )];
    assert_eq!(
        System::Flake("install".into(), substituter)
            .argv(work, Path::new("/mnt"))
            .join(" "),
        "nixos-install --no-root-passwd --root /mnt --flake /tmp/flake#install --option extra-substituters http://127.0.0.1:8787"
    );
    assert_eq!(
        System::Closure("/nix/store/s".into())
            .argv(work, Path::new("/mnt"))
            .join(" "),
        "nixos-install --no-root-passwd --root /mnt --system /nix/store/s"
    );
    let clone = Config::Clone {
        url: "https://x/os.git".into(),
        branch: Some("main".into()),
    };
    assert_eq!(
        clone.argv(work).join(" "),
        "git clone --depth 1 --branch main https://x/os.git /tmp/flake"
    );
}

#[test]
fn a_fetched_configuration_loses_its_git_directory() {
    let dir = tempfile::tempdir().unwrap();
    let from = dir.path().join("medium");
    std::fs::create_dir_all(from.join(".git")).unwrap();
    std::fs::write(from.join("flake.nix"), "{}").unwrap();
    let mut m = Machine {
        runner: Shell,
        entropy: "/dev/urandom".into(),
        committer: machine().committer,
    };
    let work = dir.path().join("work");
    m.fetch_config(&Config::Copy(from), &work).unwrap();
    assert!(work.join("flake.nix").exists());
    assert!(!work.join(".git").exists());
}

#[test]
fn a_whole_plan_runs_in_order_through_the_runner() {
    let dir = tempfile::tempdir().unwrap();
    let mut o = crate::support::options(Unlock::Keyfile);
    o.config = None;
    o.target = None;
    o.format = Format::Script(dir.path().join("disko"));
    o.system = System::Closure("/nix/store/s".into());
    o.paths = losos_install_core::Paths::impermanent(
        &dir.path().join("mnt"),
        "persist",
        &dir.path().join("keys/k"),
        Path::new("/dev/vg/persist"),
    );
    let o = losos_install_core::Options::<String> {
        before_format: vec!["before".into()],
        after_install: Vec::new(),
        drives: o.drives,
        unlock: o.unlock,
        paths: o.paths,
        config: o.config,
        work: o.work,
        target: o.target,
        format: o.format,
        system: o.system,
        until: o.until,
        persist_secrets: o.persist_secrets,
    };
    let plan = o.plan(&crate::support::disks()).unwrap();
    let mut m = machine();
    plan.execute(&mut m).unwrap();
    let kinds: Vec<Activity> = m.runner.runs.iter().map(|(a, _)| *a).collect();
    assert_eq!(
        kinds,
        vec![Activity::Format, Activity::Mount, Activity::Install]
    );
    assert_eq!(m.runner.notes.last(), Some(&Note::Done));
    // The bind's source did not exist before; the machine made it. The
    // key file was made, and copied into the initrd's and the volume's keys.
    let keys = ["mnt/etc/keys/k", "mnt/persist/etc/keys/k"];
    assert!(keys.iter().all(|k| dir.path().join(k).is_file()));
    assert_eq!(m.runner.custom, vec!["before"]);
    assert!(dir.path().join("mnt/persist/nix").is_dir());
    assert!(losos_install_core::Keyfile::is_valid(
        &std::fs::read(dir.path().join("keys/k")).unwrap()
    ));
}
