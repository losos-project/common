//! Each check against fixture trees, asserted in both directions.
//!
//! A check that only ever sees the passing case reports a pass on a machine
//! where the file it reads has moved, and nothing says otherwise.

mod support;

use losos_security_checks::{Check, Finding};
use support::Machine;

fn secure_boot_var() -> &'static str {
    "sys/firmware/efi/efivars/SecureBoot-8be4df61-93ca-11d2-aa0d-00e098032b8c"
}

fn finding(machine: &Machine, check: Check) -> Finding {
    check.observe(&machine.root()).finding()
}

#[test]
fn a_hardened_machine_meets_every_check() {
    let machine = Machine::hardened("hardened");
    for check in Check::all() {
        let seen = check.observe(&machine.root());
        assert!(seen.finding().is_met(), "{check:?}: {}", seen.evidence());
    }
}

#[test]
fn an_empty_machine_meets_no_check() {
    let machine = Machine::empty("empty");
    for check in Check::all() {
        let seen = check.observe(&machine.root());
        assert!(!seen.finding().is_met(), "{check:?}: {}", seen.evidence());
    }
}

#[test]
fn secure_boot_off_is_not_secure_boot_missing() {
    let machine = Machine::hardened("sb-off");
    machine.write(secure_boot_var(), &[0x06, 0, 0, 0, 0x00]);
    assert_eq!(finding(&machine, Check::SecureBoot), Finding::NotMet);
    machine.remove(secure_boot_var());
    assert_eq!(finding(&machine, Check::SecureBoot), Finding::Absent);
}

#[test]
fn secure_boot_is_read_as_a_byte_not_as_text() {
    let machine = Machine::hardened("sb-binary");
    machine.write(secure_boot_var(), &[0x06, 0, 0, 0, b'1']);
    assert_eq!(finding(&machine, Check::SecureBoot), Finding::NotMet);
    machine.write(secure_boot_var(), &[0x06, 0, 0]);
    assert_eq!(finding(&machine, Check::SecureBoot), Finding::Unknown);
}

#[test]
fn a_tpm_1_2_is_not_a_tpm_2_0() {
    let machine = Machine::hardened("tpm12");
    machine.write("sys/class/tpm/tpm0/tpm_version_major", b"1\n");
    assert_eq!(finding(&machine, Check::Tpm20), Finding::Unsupported);
}

#[test]
fn measured_boot_needs_the_event_log() {
    let machine = Machine::hardened("measured");
    machine.remove("sys/kernel/security/tpm0/binary_bios_measurements");
    assert_eq!(finding(&machine, Check::MeasuredBoot), Finding::NotMet);
}

#[test]
fn a_plain_disk_is_not_reported_as_encrypted() {
    let machine = Machine::hardened("plain-disk");
    machine.remove("sys/block/dm-0");
    machine.write("sys/block/sda/size", b"1024\n");
    assert_eq!(finding(&machine, Check::DiskEncryption), Finding::NotMet);
}

#[test]
fn the_mapping_name_is_in_the_evidence() {
    let machine = Machine::hardened("names");
    let luks = Check::DiskEncryption.observe(&machine.root());
    assert!(luks.evidence().contains("root"), "{}", luks.evidence());
    let verity = Check::VerityUsr.observe(&machine.root());
    assert!(verity.evidence().contains("usr"), "{}", verity.evidence());
    machine.remove("sys/block/dm-1");
    assert_eq!(finding(&machine, Check::VerityUsr), Finding::NotMet);
}

#[test]
fn lockdown_reads_the_bracketed_mode() {
    let machine = Machine::hardened("lockdown");
    machine.write(
        "sys/kernel/security/lockdown",
        b"[none] integrity confidentiality\n",
    );
    assert_eq!(finding(&machine, Check::KernelLockdown), Finding::NotMet);
    machine.write("sys/kernel/security/lockdown", b"none integrity\n");
    assert_eq!(finding(&machine, Check::KernelLockdown), Finding::Unknown);
}

#[test]
fn unsigned_modules_and_a_missing_iommu_are_not_met() {
    let machine = Machine::hardened("modules");
    machine.write("sys/module/module/parameters/sig_enforce", b"N\n");
    machine.remove("sys/class/iommu");
    assert_eq!(finding(&machine, Check::ModuleSigning), Finding::NotMet);
    assert_eq!(finding(&machine, Check::Iommu), Finding::NotMet);
}

#[test]
fn a_sysctl_below_its_floor_fails_alone() {
    let machine = Machine::hardened("sysctl-low");
    machine.write("proc/sys/kernel/kptr_restrict", b"0\n");
    assert_eq!(finding(&machine, Check::KptrRestrict), Finding::NotMet);
    assert_eq!(finding(&machine, Check::DmesgRestrict), Finding::Met);
}

#[test]
fn a_sysctl_that_is_not_a_number_is_not_met() {
    let machine = Machine::hardened("sysctl-text");
    machine.write("proc/sys/net/core/bpf_jit_harden", b"yes\n");
    assert_eq!(finding(&machine, Check::BpfJitHarden), Finding::NotMet);
    machine.remove("proc/sys/net/core/bpf_jit_harden");
    assert_eq!(finding(&machine, Check::BpfJitHarden), Finding::Absent);
}

#[test]
fn every_check_reports_where_it_looked() {
    let hardened = Machine::hardened("evidence");
    let empty = Machine::empty("evidence-empty");
    for machine in [&hardened, &empty] {
        for check in Check::all() {
            let seen = check.observe(&machine.root());
            assert!(
                seen.evidence().starts_with('/'),
                "{check:?}: {}",
                seen.evidence()
            );
        }
    }
}

#[test]
fn nothing_is_read_outside_the_root() {
    let machine = Machine::empty("rooted");
    for check in Check::all() {
        assert_ne!(
            finding(&machine, check),
            Finding::Met,
            "{check:?} escaped the root"
        );
    }
}
