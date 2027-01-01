//! What a run over the design rules found, per crate and file, and what of
//! it fails.

use std::collections::{BTreeMap, BTreeSet};

use super::record::{Record, Standing};
use super::rule::{Breach, DesignRule};
use super::settings::Settings;

/// The breaches of one file, in the crate that holds it.
pub(crate) struct Checked {
    owner: String,
    file: String,
    breaches: Vec<Breach>,
}

impl Checked {
    pub(crate) fn new(owner: &str, file: String, breaches: Vec<Breach>) -> Self {
        Checked {
            owner: owner.to_owned(),
            file,
            breaches,
        }
    }

    pub(crate) fn owner(&self) -> &str {
        &self.owner
    }

    pub(crate) fn file(&self) -> &str {
        &self.file
    }

    pub(crate) fn of(&self, rule: DesignRule) -> Vec<&Breach> {
        let all = self.breaches.iter();
        all.filter(|breach| breach.rule() == rule).collect()
    }
}

/// What fails the run, and what only informs.
#[derive(Default)]
pub(crate) struct DesignReport {
    broken: Vec<String>,
    rules: BTreeSet<DesignRule>,
    fell: Vec<String>,
    /// How many new findings there are of a rule that waits.
    waiting: BTreeMap<DesignRule, (usize, String)>,
}

impl DesignReport {
    /// A problem that is no rule, such as a file that does not parse.
    pub(crate) fn fail(&mut self, line: String) {
        self.broken.push(line);
    }

    /// Weighs one file against its crate's record.
    pub(crate) fn weigh(
        &mut self,
        checked: &Checked,
        records: &BTreeMap<String, Record>,
        settings: &Settings,
    ) {
        let none = Record::default();
        let record = records.get(checked.owner()).unwrap_or(&none);
        let file = checked.file();
        for rule in DesignRule::all() {
            let found = checked.of(rule);
            match record.standing(file, rule, found.len()) {
                Standing::Over { may } => {
                    if let Some(until) = settings.waits_for(rule) {
                        let entry = self.waiting.entry(rule);
                        entry.or_insert((0, until.to_owned())).0 += found.len() - may;
                    } else {
                        self.list(file, rule, may, &found);
                    }
                }
                Standing::Under { may } => {
                    let (now, rule) = (found.len(), rule.name());
                    self.fell
                        .push(format!("  {file}: {now} × {rule}, {may} recorded"));
                }
                Standing::Kept => {}
            }
        }
    }

    fn list(&mut self, file: &str, rule: DesignRule, may: usize, found: &[&Breach]) {
        self.rules.insert(rule);
        let name = rule.name();
        if may > 0 {
            let now = found.len();
            let line = format!("  {file}: {now} × {name}, {may} recorded; one of:");
            self.broken.push(line);
        }
        for breach in found {
            let (line, what) = (breach.line(), breach.what());
            self.broken
                .push(format!("  {file}:{line}: {what} ({name})"));
        }
    }

    /// Prints the report; true when nothing fails.
    pub(crate) fn print(&self) -> bool {
        if !self.fell.is_empty() {
            println!(
                "These counts fell; `cargo losos-rules --design --update` records it:\n{}",
                self.fell.join("\n")
            );
        }
        for (rule, (count, until)) in &self.waiting {
            println!("{count} new × {}, which waits: {until}", rule.name());
        }
        if self.broken.is_empty() {
            return true;
        }
        eprintln!("Design rules broken:\n{}", self.broken.join("\n"));
        for rule in &self.rules {
            eprintln!("  {}: {}", rule.name(), rule.explain());
        }
        eprintln!(
            "Old code that moved to another file keeps its findings: run \
             `cargo losos-rules --design --update`. What a rule does not mean goes under \
             `allowed` in nix/design-rules/<crate>.json, with the reason."
        );
        false
    }
}
