//! Fixtures shared by the tests: a disk tree and options for each mode.

use std::path::{Path, PathBuf};

use losos_install_core::{
    Config, Drives, Format, Lsblk, Options, Paths, Plan, Step, System, Target, Unlock, Until,
};

/// The caller's own step in tests: a name.
pub(crate) type Plain = Options<&'static str>;

/// Two empty disks and the medium, mounted.
pub(crate) fn disks() -> Lsblk {
    Lsblk::parse(
        r#"{"blockdevices":[
          {"name":"sda","size":64000000000,"rm":false,"type":"disk","mountpoints":[null],
           "children":[{"name":"sda1","size":1,"type":"part","mountpoints":["/iso"]}]},
          {"name":"vdb","size":32000000000,"rm":false,"type":"disk","mountpoints":[null]},
          {"name":"nvme0n1","size":512000000000,"rm":0,"type":"disk"}
        ]}"#,
    )
    .unwrap()
}

/// The paths of a tmpfs root over `/mnt/persist`.
pub(crate) fn paths() -> Paths {
    Paths::impermanent(
        Path::new("/mnt"),
        "persist",
        Path::new("/etc/keys/persist-keyfile"),
        Path::new("/dev/persist-vg/persist"),
    )
}

/// A full install from a cloned flake, with the given unlock.
pub(crate) fn options(unlock: Unlock) -> Plain {
    Options {
        drives: Drives::Detect {
            min_bytes: 1_000_000_000,
        },
        unlock,
        paths: paths(),
        config: Some(Config::Clone {
            url: "https://example.org/os.git".into(),
            branch: Some("channel/daily".into()),
        }),
        work: PathBuf::from("/tmp/flake"),
        target: Some(Target {
            path: PathBuf::from("modules/install-target.nix"),
            text: "{ }\n".into(),
        }),
        format: Format::Flake("install".into()),
        system: System::Flake("install".into(), Vec::new()),
        until: Until::Installed,
        persist_secrets: Vec::new(),
        before_format: Vec::new(),
        after_install: Vec::new(),
    }
}

/// Where the first step matching `pred` is; panics when there is none.
pub(crate) fn at(plan: &Plan<&'static str>, pred: impl Fn(&Step<&'static str>) -> bool) -> usize {
    plan.position(pred).expect("no such step")
}

/// Every secret copy's destination, in order.
pub(crate) fn copies(plan: &Plan<&'static str>) -> Vec<String> {
    plan.0
        .iter()
        .filter_map(|s| match s {
            Step::CopySecret(_, dst) => Some(dst.display().to_string()),
            _ => None,
        })
        .collect()
}
