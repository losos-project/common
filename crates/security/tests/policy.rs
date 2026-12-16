//! Verdicts and the overall level under a caller-chosen policy.

mod support;

use losos_security_checks::{Assessment, Check, Expect, Policy, Verdict};
use support::Machine;

fn box_policy() -> Policy {
    Policy::required()
        .with(Check::KernelLockdown, Expect::NotApplicable)
        .with(Check::ModuleSigning, Expect::NotApplicable)
}

#[test]
fn a_hardened_machine_passes_everything_at_level_three() {
    let machine = Machine::hardened("pass");
    let assessment = Assessment::run(&machine.root(), &Policy::required());
    assert!(assessment.passed());
    assert_eq!(assessment.overall_level(), 3);
    assert!(
        assessment
            .outcomes()
            .iter()
            .all(|o| o.verdict() == Verdict::Pass)
    );
}

#[test]
fn an_empty_machine_fails_everything_at_level_zero() {
    let machine = Machine::empty("fail");
    let assessment = Assessment::run(&machine.root(), &Policy::required());
    assert!(!assessment.passed());
    assert_eq!(assessment.overall_level(), 0);
    assert!(
        assessment
            .outcomes()
            .iter()
            .all(|o| o.verdict() == Verdict::Fail)
    );
}

#[test]
fn an_unlisted_check_is_required() {
    assert_eq!(Policy::required().expect(Check::Iommu), Expect::Required);
    assert_eq!(box_policy().expect(Check::Iommu), Expect::Required);
    assert_eq!(
        box_policy().expect(Check::ModuleSigning),
        Expect::NotApplicable
    );
}

#[test]
fn a_box_without_lockdown_still_reaches_level_three() {
    let machine = Machine::hardened("box");
    machine.write(
        "sys/kernel/security/lockdown",
        b"[none] integrity confidentiality\n",
    );
    machine.remove("sys/module/module/parameters/sig_enforce");

    let strict = Assessment::run(&machine.root(), &Policy::required());
    assert!(!strict.passed());
    assert_eq!(strict.overall_level(), 2);

    let relaxed = Assessment::run(&machine.root(), &box_policy());
    assert!(relaxed.passed());
    assert_eq!(relaxed.overall_level(), 3);
    let lockdown = relaxed.outcome(Check::KernelLockdown).unwrap();
    assert_eq!(lockdown.verdict(), Verdict::Skipped);
    assert!(
        lockdown.evidence().contains("[none]"),
        "{}",
        lockdown.evidence()
    );
}

#[test]
fn an_optional_failure_warns_and_never_lowers_the_level() {
    let machine = Machine::hardened("optional");
    machine.write(
        "sys/kernel/security/lockdown",
        b"[none] integrity confidentiality\n",
    );
    let policy = Policy::required().with(Check::KernelLockdown, Expect::Optional);
    let assessment = Assessment::run(&machine.root(), &policy);

    assert!(assessment.passed());
    assert_eq!(assessment.overall_level(), 3);
    let lockdown = assessment.outcome(Check::KernelLockdown).unwrap();
    assert_eq!(lockdown.verdict(), Verdict::Warn);
}

#[test]
fn the_level_is_the_weakest_link_not_an_average() {
    // Eleven passes and one level-1 failure is a level-0 machine.
    let machine = Machine::hardened("weakest");
    machine.write("sys/class/tpm/tpm0/tpm_version_major", b"1\n");
    let assessment = Assessment::run(&machine.root(), &Policy::required());
    let passes = assessment
        .outcomes()
        .iter()
        .filter(|o| o.verdict() == Verdict::Pass)
        .count();
    assert_eq!(passes, 11);
    assert_eq!(assessment.overall_level(), 0);
}

#[test]
fn a_level_with_no_required_check_is_not_reached() {
    let machine = Machine::hardened("untested");
    let mut policy = Policy::required();
    for check in Check::all() {
        if check.level().number() == 2 {
            policy = policy.with(check, Expect::NotApplicable);
        }
    }
    let assessment = Assessment::run(&machine.root(), &policy);
    assert!(assessment.passed());
    assert_eq!(assessment.overall_level(), 1);
}

#[test]
fn every_outcome_carries_evidence_whatever_the_policy() {
    let machine = Machine::hardened("evidence");
    let policy = Policy::required().with(Check::Iommu, Expect::NotApplicable);
    let assessment = Assessment::run(&machine.root(), &policy);
    assert_eq!(assessment.outcomes().len(), Check::all().len());
    for outcome in assessment.outcomes() {
        assert!(outcome.evidence().starts_with('/'), "{:?}", outcome.check());
    }
}

#[test]
fn checks_have_distinct_ids_and_wording() {
    let mut ids: Vec<_> = Check::all().iter().map(|c| c.id()).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 12);
    for check in Check::all() {
        assert!(!check.summary().is_empty() && !check.description().is_empty());
    }
}
