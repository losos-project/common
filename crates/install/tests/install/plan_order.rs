//! The order of the destructive steps, asserted on the plan.

use std::path::PathBuf;

use crate::support::{at, copies, options};
use losos_install_core::{
    Format, Note, Refusal, Step, System, Tang, Target, Unlock, UnlockKind, Until,
};

fn tang() -> Tang {
    Tang::parse("http://192.168.1.2:7500#x3ZDsT7uAzTcJiJ9qZ7f0wJ8Kq0pEJ2O5b5b7l7XyZk").unwrap()
}

#[test]
fn tpm_enrols_right_after_disko_and_keeps_the_key_off_the_esp() {
    let plan = options(Unlock::Tpm).plan(&crate::support::disks()).unwrap();
    let key = at(&plan, |s| matches!(s, Step::EnsureKeyfile(_)));
    let target = at(&plan, |s| matches!(s, Step::WriteFile(..)));
    let disko = at(&plan, |s| matches!(s, Step::Format(..)));
    let enrol = at(&plan, |s| matches!(s, Step::EnrollTpm(..)));
    let bind = at(&plan, |s| matches!(s, Step::BindMount(..)));
    let install = at(&plan, |s| matches!(s, Step::Install(..)));
    let lay = at(&plan, |s| matches!(s, Step::LayConfig(..)));
    assert!(key < target && target < disko);
    assert_eq!(enrol, disko + 1, "enrol before anything slow");
    assert!(enrol < bind && bind < install && install < lay);
    assert_eq!(
        plan.0[enrol],
        Step::EnrollTpm(
            "/dev/persist-vg/persist".into(),
            "/etc/keys/persist-keyfile".into()
        )
    );
    assert_eq!(copies(&plan), vec!["/mnt/persist/etc/keys/persist-keyfile"]);
    assert!(!plan.0.contains(&Step::Note(Note::KeyOnBootPartition)));
}

#[test]
fn keyfile_bakes_the_key_into_the_initrd_never_touches_a_chip_and_warns_last() {
    let plan = options(Unlock::Keyfile)
        .plan(&crate::support::disks())
        .unwrap();
    assert!(
        plan.position(|s| matches!(s, Step::EnrollTpm(..) | Step::SealClevis(..)))
            .is_none()
    );
    assert_eq!(
        copies(&plan),
        vec![
            "/mnt/etc/keys/persist-keyfile",
            "/mnt/persist/etc/keys/persist-keyfile"
        ]
    );
    let install = at(&plan, |s| matches!(s, Step::Install(..)));
    let copy = at(&plan, |s| matches!(s, Step::CopySecret(..)));
    assert!(
        copy < install,
        "the bootloader install reads the initrd secret"
    );
    let n = plan.0.len();
    assert_eq!(plan.0[n - 2], Step::Note(Note::KeyOnBootPartition));
    assert_eq!(plan.0[n - 1], Step::Note(Note::Done));
    assert_eq!(plan.0[2], Step::Note(Note::KeyOnBootPartition));
}

#[test]
fn clevis_seals_instead_of_a_token_and_stages_the_jwe_twice() {
    let plan = options(Unlock::Clevis(vec![tang()]))
        .plan(&crate::support::disks())
        .unwrap();
    assert!(
        plan.position(|s| matches!(s, Step::EnrollTpm(..)))
            .is_none()
    );
    let disko = at(&plan, |s| matches!(s, Step::Format(..)));
    let seal = at(&plan, |s| matches!(s, Step::SealClevis(..)));
    assert_eq!(seal, disko + 1);
    assert_eq!(
        copies(&plan),
        vec![
            "/mnt/etc/keys/persist.jwe",
            "/mnt/persist/etc/keys/persist-keyfile",
            "/mnt/persist/etc/keys/persist.jwe",
        ]
    );
    assert_eq!(plan.0[1], Step::Note(Note::Unlock(UnlockKind::Clevis)));
}

#[test]
fn extra_secrets_go_only_into_the_volume() {
    let mut o = options(Unlock::Tpm);
    o.persist_secrets = vec![PathBuf::from("/etc/keys/tang-edge.json")];
    let plan = o.plan(&crate::support::disks()).unwrap();
    assert_eq!(
        copies(&plan).last().unwrap(),
        "/mnt/persist/etc/keys/tang-edge.json"
    );
}

#[test]
fn the_callers_steps_run_where_promised() {
    let mut o = options(Unlock::Tpm);
    o.before_format = vec!["name the machine"];
    o.after_install = vec!["register"];
    let plan = o.plan(&crate::support::disks()).unwrap();
    let target = at(&plan, |s| matches!(s, Step::WriteFile(..)));
    let named = at(&plan, |s| *s == Step::Custom("name the machine"));
    let disko = at(&plan, |s| matches!(s, Step::Format(..)));
    let lay = at(&plan, |s| matches!(s, Step::LayConfig(..)));
    let reg = at(&plan, |s| *s == Step::Custom("register"));
    assert!(target < named && named < disko && lay < reg);
}

#[test]
fn the_target_goes_into_the_clone_after_it_is_fetched() {
    let plan = options(Unlock::Tpm).plan(&crate::support::disks()).unwrap();
    let fetch = at(&plan, |s| matches!(s, Step::FetchConfig(..)));
    let write = at(
        &plan,
        |s| matches!(s, Step::WriteFile(p, _) if p.ends_with("modules/install-target.nix")),
    );
    assert_eq!(write, fetch + 1);
    assert!(matches!(&plan.0[write], Step::WriteFile(p, _) if p.starts_with("/tmp/flake")));
}

#[test]
fn formatted_stops_after_the_enrolment_and_mounted_after_the_bind() {
    let mut o = options(Unlock::Tpm);
    o.until = Until::Formatted;
    let plan = o.plan(&crate::support::disks()).unwrap();
    assert!(matches!(
        plan.0.last(),
        Some(Step::Note(Note::Stopped(Until::Formatted)))
    ));
    assert!(
        plan.position(|s| matches!(s, Step::BindMount(..)))
            .is_none()
    );
    o.until = Until::Mounted;
    let plan = o.plan(&crate::support::disks()).unwrap();
    let n = plan.0.len();
    assert!(matches!(plan.0[n - 2], Step::BindMount(..)));
    assert!(
        plan.position(|s| matches!(s, Step::Install(..) | Step::CopySecret(..)))
            .is_none()
    );
}

#[test]
fn an_offline_install_needs_no_configuration() {
    let mut o = options(Unlock::Tpm);
    o.config = None;
    o.format = Format::Script("/nix/store/x-disko".into());
    o.system = System::Closure("/nix/store/y-system".into());
    o.target = Some(Target {
        path: "/mnt/etc/nixos/install-target.nix".into(),
        text: String::new(),
    });
    let plan = o.plan(&crate::support::disks()).unwrap();
    assert!(
        plan.position(|s| matches!(s, Step::FetchConfig(..) | Step::LayConfig(..)))
            .is_none()
    );
    assert!(plan.0.contains(&Step::Install(
        System::Closure("/nix/store/y-system".into()),
        "/tmp/flake".into(),
        "/mnt".into()
    )));
}

#[test]
fn a_flake_step_or_a_relative_target_without_a_configuration_is_refused() {
    let mut o = options(Unlock::Tpm);
    o.config = None;
    assert_eq!(o.plan(&crate::support::disks()), Err(Refusal::NoConfig));
    o.format = Format::Script("/s".into());
    assert_eq!(o.plan(&crate::support::disks()), Err(Refusal::NoConfig));
    o.system = System::Closure("/c".into());
    assert_eq!(
        o.plan(&crate::support::disks()),
        Err(Refusal::RelativeTarget)
    );
    // Stopping before the install needs no system from the flake.
    o.system = System::Flake("install".into(), Vec::new());
    o.target = None;
    o.until = Until::Mounted;
    assert!(o.plan(&crate::support::disks()).is_ok());
}
