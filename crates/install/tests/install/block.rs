//! Which disks: detection over lsblk output, and explicit lists.

use losos_install_core::{Drives, Lsblk, Refusal};

#[test]
fn finds_the_empty_disks_and_skips_the_mounted_medium() {
    assert_eq!(
        crate::support::disks().candidates(1_000_000_000),
        vec!["/dev/vdb", "/dev/nvme0n1"]
    );
}

#[test]
fn leaves_out_removable_small_and_non_disk_devices() {
    let l = Lsblk::parse(
        r#"{"blockdevices":[
          {"name":"sdb","size":64000000000,"rm":true,"type":"disk"},
          {"name":"sdc","size":64000000000,"rm":1,"type":"disk"},
          {"name":"sdd","size":500000000,"rm":false,"type":"disk"},
          {"name":"sr0","size":64000000000,"rm":false,"type":"rom"},
          {"name":"sde","size":64000000000,"rm":false,"type":"disk","mountpoint":"/"}
        ]}"#,
    )
    .unwrap();
    assert_eq!(l.candidates(1_000_000_000), Vec::<String>::new());
}

#[test]
fn a_mount_deep_in_the_tree_rules_the_disk_out() {
    let l = Lsblk::parse(
        r#"{"blockdevices":[{"name":"sda","size":64000000000,"type":"disk",
          "children":[{"name":"sda2","type":"part","children":[
            {"name":"vg-root","type":"lvm","mountpoints":["/"]}]}]}]}"#,
    )
    .unwrap();
    assert_eq!(l.candidates(0), Vec::<String>::new());
}

#[test]
fn named_drives_bypass_detection_and_an_empty_list_is_refused() {
    let named = Drives::Named(vec!["/dev/sda".into()]);
    assert_eq!(
        named.resolve(&crate::support::disks()).unwrap(),
        vec!["/dev/sda"]
    );
    assert_eq!(
        Drives::Named(Vec::new()).resolve(&crate::support::disks()),
        Err(Refusal::NoDrives)
    );
}

#[test]
fn no_candidate_is_a_refusal_not_an_empty_wipe() {
    let none = Lsblk::parse(r#"{"blockdevices":[]}"#).unwrap();
    assert_eq!(
        Drives::Detect { min_bytes: 1 }.resolve(&none),
        Err(Refusal::NoCandidates)
    );
}
