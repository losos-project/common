//! The `units` import: the `systemd-run` line, and what it refuses.

use losos_plugin_host::wit::Error;
use losos_plugin_host::wit::units::{Spec, UnitState};
use losos_plugin_host::{Access, FileRoot, UnitGrant, Units};

fn units() -> Units {
    Units {
        prefix: "losos-backup-".to_string(),
        programs: vec!["/nix/store/x-backup/bin/backup".to_string()],
    }
}

fn spec(name: &str, argv: &[&str]) -> Spec {
    Spec {
        name: name.to_string(),
        argv: argv.iter().map(ToString::to_string).collect(),
        properties: vec![],
        env: vec![],
        log: None,
    }
}

#[test]
fn a_unit_is_launched_with_options_before_the_program() {
    let dir = std::env::temp_dir().join(format!("losos-units-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let dir = dir.display().to_string();
    let roots = vec![FileRoot {
        path: dir.clone(),
        access: Access::Rw,
        chown: vec![],
    }];
    let u = units();
    let backup = u.programs[0].clone();
    let grant = UnitGrant {
        units: Some(&u),
        roots: &roots,
    };
    let mut s = spec("losos-backup-1", &[&backup, "--now"]);
    s.properties = vec!["EnvironmentFile=/var/lib/losos/backup/env".to_string()];
    s.env = vec![("RESTIC_PASSWORD_FILE".to_string(), "/x".to_string())];
    s.log = Some(format!("{dir}/log"));
    let args = grant.launch_args(&s).unwrap();
    let at = args.iter().position(|a| *a == backup).unwrap();
    assert!(args[..at].iter().all(|a| a.starts_with("--")), "{args:?}");
    assert_eq!(args[at + 1], "--now");
    assert!(args.contains(&"--unit=losos-backup-1".to_string()));
    assert!(args.contains(&"--setenv=RESTIC_PASSWORD_FILE=/x".to_string()));
    assert!(args.contains(&format!("--property=StandardOutput=append:{dir}/log")));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn what_the_manifest_does_not_grant_is_denied() {
    let u = units();
    let backup = u.programs[0].as_str();
    let grant = UnitGrant {
        units: Some(&u),
        roots: &[],
    };
    for s in [
        spec("losos-rebuild-1", &[backup]),
        spec("losos-backup-", &[backup]),
        spec("losos-backup-1.service", &[backup]),
        spec("losos-backup-a b", &[backup]),
        spec("losos-backup-1", &["/bin/sh", "-c", "id"]),
        spec("losos-backup-1", &[]),
    ] {
        assert!(
            matches!(grant.launch_args(&s), Err(Error::Denied(_))),
            "{s:?}"
        );
    }
    for prop in [
        "ExecStartPre=/bin/sh",
        "User=root",
        "DynamicUser=yes",
        "StandardOutput=file:/etc/shadow",
        "Nonsense",
        "Description=a\nExecStart=x",
    ] {
        let mut s = spec("losos-backup-1", &[backup]);
        s.properties = vec![prop.to_string()];
        assert!(
            matches!(grant.launch_args(&s), Err(Error::Denied(_))),
            "{prop}"
        );
    }
    let mut s = spec("losos-backup-1", &[backup]);
    s.log = Some("/etc/shadow".to_string());
    assert!(matches!(grant.launch_args(&s), Err(Error::Denied(_))));
    let none = UnitGrant {
        units: None,
        roots: &[],
    };
    let s = spec("losos-backup-1", &[backup]);
    assert!(matches!(none.launch_args(&s), Err(Error::Denied(_))));
}

#[test]
fn states_are_read_from_systemctl_show() {
    assert_eq!(
        UnitState::classify("loaded", "active", "0"),
        UnitState::Running
    );
    assert_eq!(
        UnitState::classify("loaded", "inactive", "0"),
        UnitState::Succeeded
    );
    assert_eq!(
        UnitState::classify("loaded", "inactive", "3"),
        UnitState::Failed
    );
    assert_eq!(
        UnitState::classify("loaded", "failed", "0"),
        UnitState::Failed
    );
    assert_eq!(
        UnitState::classify("not-found", "inactive", "0"),
        UnitState::Absent
    );
}
