//! A failed install's report, with and without a section of the caller's.

use losos_report_core::{Failure, Section, System};

/// What a caller adds after the System table.
struct Spikes;

impl Section for Spikes {
    fn render(&self, budget: usize) -> String {
        assert!(budget > 1000);
        "\nWhile it ran:\n- Memory use reached 96%.\n".into()
    }
}

/// A failure at the second of five steps, with more output than fits.
struct Fixture;

impl Fixture {
    fn failure() -> Failure {
        Failure {
            step: "Erasing and encrypting the disks".into(),
            position: (2, 5),
            message: "disko failed (exit status: 1) on 10.0.0.2".into(),
            log: (0..300)
                .map(|i| format!("line {i} {}", "x".repeat(400)))
                .collect(),
        }
    }
}

#[test]
fn a_failure_report_says_where_it_stopped_and_fits_on_github() {
    let system = System {
        release: "v0.6.1, x86_64".into(),
        firmware: "UEFI".into(),
        ..System::default()
    };
    let journal: Vec<String> = (0..200).map(|i| format!("journal {i}")).collect();
    let report = Fixture::failure().report(&system, &[("Disks", "/dev/vda")], &Spikes, &journal);
    assert!(
        report
            .title
            .starts_with("Installer: disko failed (exit status: 1) on [IP] [")
    );
    assert!(report.title.ends_with(&format!("[{}]", report.fingerprint)));
    assert!(
        report
            .body
            .contains("**Erasing and encrypting the disks** (step 2 of 5)")
    );
    assert!(report.body.contains("| Disks | /dev/vda |"));
    assert!(report.body.contains("While it ran:"));
    assert!(report.body.contains("Install output (300 lines)"));
    assert!(report.body.contains("line 299 "));
    assert!(report.body.contains("earlier lines left out"));
    assert!(report.body.contains("Sent by the LosOS installer."));
    assert!(report.body.len() < 65_536);
}

#[test]
fn a_failure_before_any_step_says_so() {
    let failure = Failure {
        position: (0, 0),
        ..Fixture::failure()
    };
    let report = failure.report(&System::default(), &[], &(), &[]);
    assert!(
        report
            .body
            .starts_with("The install stopped before its first step:")
    );
    assert!(!report.body.contains("Journal warnings"));
    assert_eq!(report.fingerprint, Fixture::failure().fingerprint());
}
