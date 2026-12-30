//! A sysctl the kernel keeps from a sandboxed caller, read from its copy.

mod support;

use losos_security_checks::{Check, Finding, Observation, Root};
use support::Machine;

/// A knob that is there and not readable: a folder is, whoever runs this.
fn withheld(name: &str) -> Machine {
    let machine = Machine::hardened(name);
    machine.remove("proc/sys/net/core/bpf_jit_harden");
    machine.write("proc/sys/net/core/bpf_jit_harden/.keep", b"");
    machine
}

fn observe(root: Root) -> Observation {
    Check::BpfJitHarden.observe(&root.with_copies("/run/checks"))
}

#[test]
fn a_withheld_knob_is_unknown_and_not_absent() {
    let machine = withheld("withheld");
    let seen = Check::BpfJitHarden.observe(&machine.root());
    assert_eq!(seen.finding(), Finding::Unknown);
    assert!(seen.evidence().ends_with("cannot be read"));
}

#[test]
fn a_withheld_knob_is_read_from_its_copy() {
    let machine = withheld("copied");
    assert_eq!(observe(machine.root()).finding(), Finding::Unknown);
    machine.write("run/checks/net.core.bpf_jit_harden", b"2\n");
    assert_eq!(observe(machine.root()).finding(), Finding::Met);
    machine.write("run/checks/net.core.bpf_jit_harden", b"0\n");
    assert_eq!(observe(machine.root()).finding(), Finding::NotMet);
}

#[test]
fn the_knob_itself_goes_before_its_copy() {
    let machine = Machine::hardened("both");
    machine.write("proc/sys/net/core/bpf_jit_harden", b"0\n");
    machine.write("run/checks/net.core.bpf_jit_harden", b"2\n");
    assert_eq!(observe(machine.root()).finding(), Finding::NotMet);
}
