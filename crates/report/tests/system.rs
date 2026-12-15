//! The System table and where reports go.

use losos_report_core::{Meminfo, OsRelease, System, SystemFiles, Target};

#[test]
fn the_system_table_leaves_out_what_it_does_not_know() {
    let system = System::from_files(
        &SystemFiles {
            os_release: "NAME=LosOS\nVERSION_ID=\"26.11\"\nIMAGE_VERSION=\"v0.6.1\"\n".into(),
            cpuinfo: "processor\t: 0\nmodel name\t: Intel N100 | x\nprocessor\t: 1\n".into(),
            meminfo: "MemTotal:        4028756 kB\nMemFree: 1 kB\n".into(),
            kernel: "6.18.1\n".into(),
            efi: true,
            ..SystemFiles::default()
        },
        "x86_64",
    );
    let table = system.table(&[("Unit", "lososd.service"), ("App", "")]);
    assert!(table.contains("| LosOS | v0.6.1, x86_64 |"));
    assert!(table.contains("| CPU | Intel N100 \\| x (2 threads) |"));
    assert!(table.contains("| Memory | 3.8 GiB |"));
    assert!(table.contains("| Firmware | UEFI |"));
    assert!(table.contains("| Kernel | 6.18.1 |"));
    assert!(table.contains("| Unit | lososd.service |"));
    assert!(!table.contains("| App |"));
    assert!(!table.contains("| Machine |"));
    let bios = System::from_files(&SystemFiles::default(), "aarch64");
    assert_eq!(
        (bios.release.as_str(), bios.firmware.as_str()),
        ("aarch64", "BIOS")
    );
}

#[test]
fn procfs_and_os_release_fields_are_read() {
    let meminfo = Meminfo("MemTotal: 8000 kB\nMemAvailable:   2000 kB\n");
    assert_eq!(meminfo.field("MemAvailable"), Some(2000));
    assert_eq!(meminfo.field("Mem"), None);
    assert_eq!(
        OsRelease("NAME=x\nIMAGE_VERSION=\"20261027.081500\"\n")
            .version()
            .as_deref(),
        Some("20261027.081500")
    );
    assert_eq!(
        OsRelease("VERSION_ID=26.11\n").version().as_deref(),
        Some("26.11")
    );
    assert_eq!(OsRelease("NAME=x\n").version(), None);
}

#[test]
fn a_target_needs_a_repository_and_a_client() {
    assert_eq!(
        Target::from_settings(Some("dasmatus/losos"), Some(" "), None, None),
        None
    );
    assert_eq!(
        Target::from_settings(Some("not a repo"), Some("Iv1"), None, None),
        None
    );
    let target = Target::from_settings(Some("dasmatus/losos"), Some("Iv1"), None, Some(""));
    let target = target.expect("a target");
    assert_eq!(target.login, "https://github.com");
    assert_eq!(target.api, "https://api.github.com");
    assert!(!Target::is_repo("a/b/c"));
    assert!(Target::is_repo("losos-project/desktop"));
}
