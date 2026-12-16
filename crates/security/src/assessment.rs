use crate::{Check, Expect, Finding, Level, Observation, Policy, Root, Verdict};

/// One check's observation, judged against what the policy expects.
#[derive(Clone, Debug)]
pub struct Outcome {
    check: Check,
    expect: Expect,
    observation: Observation,
}

impl Outcome {
    #[must_use]
    pub fn check(&self) -> Check {
        self.check
    }

    #[must_use]
    pub fn expect(&self) -> Expect {
        self.expect
    }

    #[must_use]
    pub fn finding(&self) -> Finding {
        self.observation.finding()
    }

    /// The path read and what was found, whatever the policy says.
    #[must_use]
    pub fn evidence(&self) -> &str {
        self.observation.evidence()
    }

    #[must_use]
    pub fn verdict(&self) -> Verdict {
        self.expect.judge(self.finding().is_met())
    }
}

/// Every check run against one root and judged by one policy.
#[derive(Clone, Debug)]
pub struct Assessment {
    outcomes: Vec<Outcome>,
}

impl Assessment {
    /// Run every check in [`Check::all`] order and judge each.
    #[must_use]
    pub fn run(root: &Root, policy: &Policy) -> Self {
        let outcomes = Check::all()
            .into_iter()
            .map(|check| Outcome {
                check,
                expect: policy.expect(check),
                observation: check.observe(root),
            })
            .collect();
        Self { outcomes }
    }

    #[must_use]
    pub fn outcomes(&self) -> &[Outcome] {
        &self.outcomes
    }

    /// The outcome of one check.
    #[must_use]
    pub fn outcome(&self, check: Check) -> Option<&Outcome> {
        self.outcomes.iter().find(|outcome| outcome.check == check)
    }

    /// Whether no required check failed.
    #[must_use]
    pub fn passed(&self) -> bool {
        self.outcomes.iter().all(|o| o.verdict() != Verdict::Fail)
    }

    /// The weakest link: the highest level (1 to 3, or 0) with every
    /// required check passing at it and below. Not a score. A level with
    /// no required check does not count as passed, since `all()` over
    /// nothing is true and would flatter a machine for testing nothing.
    #[must_use]
    pub fn overall_level(&self) -> u8 {
        let mut reached = 0;
        for level in Level::ladder() {
            let mut required = self.required_at(level).peekable();
            if required.peek().is_none() || !required.all(|o| o.verdict() == Verdict::Pass) {
                break;
            }
            reached = level.number();
        }
        reached
    }

    fn required_at(&self, level: Level) -> impl Iterator<Item = &Outcome> {
        self.outcomes
            .iter()
            .filter(move |o| o.expect == Expect::Required && o.check.level() == level)
    }
}
