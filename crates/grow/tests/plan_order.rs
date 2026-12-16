//! The order of a grow's steps and the exact command lines, asserted on the
//! plan without touching a disk.

use losos_grow::{GrowAction, VgFree, Volume};

/// 4 MiB extents, the lvm2 default.
fn free(extents: u64) -> VgFree {
    VgFree {
        free_extents: extents,
        extent_bytes: 4 * 1024 * 1024,
    }
}

fn encrypted() -> Volume {
    Volume {
        group: "persist-vg".into(),
        logical: "persist".into(),
        mapping: Some("persist".into()),
    }
}

#[test]
fn no_free_extents_is_an_error_not_an_empty_plan() {
    let err = GrowAction::plan(&encrypted(), free(0), None).unwrap_err();
    let text = err.to_string();
    assert!(text.contains("persist-vg has no free extents"), "{text}");
    // It must say what to do: the box may have no shell to look from.
    assert!(text.contains("vgextend"), "{text}");
}

#[test]
fn the_plan_is_exactly_extend_then_luks_then_fs() {
    // resize2fs asks the LUKS mapping how big it is, so running it before
    // `cryptsetup resize` reads the pre-grow size and no-ops with success.
    let plan = GrowAction::plan(&encrypted(), free(512), None).unwrap();
    assert_eq!(
        plan,
        vec![
            GrowAction::ExtendLv { extents: 512 },
            GrowAction::ResizeLuks { key_file: None },
            GrowAction::ResizeFs,
        ]
    );
}

#[test]
fn lvextend_claims_every_free_extent_with_a_plus() {
    let plan = GrowAction::plan(&encrypted(), free(77), None).unwrap();
    // `-l +77`, not `-l 77`: without the plus lvextend reads an absolute
    // count and shrinks a larger volume, which destroys a mounted ext4.
    assert_eq!(
        plan[0].argv(&encrypted()),
        vec!["lvextend", "-l", "+77", "/dev/persist-vg/persist"]
    );
}

#[test]
fn resize_commands_address_the_mapping_not_the_logical_volume() {
    let volume = encrypted();
    let plan = GrowAction::plan(&volume, free(1), None).unwrap();
    assert_eq!(
        plan[1].argv(&volume),
        vec!["cryptsetup", "resize", "persist"]
    );
    // Given the logical volume, resize2fs would read the LUKS header as a
    // filesystem and refuse, or worse.
    assert_eq!(
        plan[2].argv(&volume),
        vec!["resize2fs", "/dev/mapper/persist"]
    );
}

#[test]
fn a_key_file_is_passed_to_cryptsetup_and_to_nothing_else() {
    let volume = encrypted();
    let plan = GrowAction::plan(&volume, free(8), Some("/etc/keys/persist-keyfile")).unwrap();
    assert_eq!(
        plan[1].argv(&volume),
        vec![
            "cryptsetup",
            "resize",
            "persist",
            "--key-file",
            "/etc/keys/persist-keyfile"
        ]
    );
    let key = "--key-file".to_string();
    assert!(!plan[0].argv(&volume).contains(&key));
    assert!(!plan[2].argv(&volume).contains(&key));
}

#[test]
fn without_luks_there_is_no_cryptsetup_step_and_resize2fs_takes_the_volume() {
    let volume = Volume {
        group: "data-vg".into(),
        logical: "data".into(),
        mapping: None,
    };
    let plan = GrowAction::plan(&volume, free(3), Some("/ignored")).unwrap();
    assert_eq!(
        plan,
        vec![GrowAction::ExtendLv { extents: 3 }, GrowAction::ResizeFs]
    );
    assert_eq!(
        plan[1].argv(&volume),
        vec!["resize2fs", "/dev/data-vg/data"]
    );
}

#[test]
fn free_bytes_multiplies_out_and_does_not_overflow() {
    assert_eq!(free(512).free_bytes(), 2 * 1024 * 1024 * 1024);
    assert_eq!(free(u64::MAX).free_bytes(), u64::MAX);
}
