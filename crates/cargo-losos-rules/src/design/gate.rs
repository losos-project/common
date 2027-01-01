//! The run over the design rules: the files, the records, the verdict.

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, Result, bail};

use super::files::Sheet;
use super::record::Record;
use super::report::{Checked, DesignReport};
use super::rule::{Breach, DesignRule};
use super::settings::Settings;
use super::source::SourceCheck;
use crate::args::Args;
use crate::baseline::Counts;
use crate::test_code::TestCode;
use crate::workspace::Workspace;

/// One run over the workspace, or over the files named.
pub(crate) struct DesignGate {
    workspace: Workspace,
    settings: Settings,
    records: BTreeMap<String, Record>,
    checked: Vec<Checked>,
    report: DesignReport,
}

impl DesignGate {
    pub(crate) fn run(args: &Args) -> Result<()> {
        let workspace = Workspace::load()?;
        let root = workspace.workspace_root();
        let mut gate = DesignGate {
            settings: Settings::load(root)?,
            records: Record::load(root)?,
            workspace,
            checked: Vec::new(),
            report: DesignReport::default(),
        };
        if args.init()
            && gate
                .records
                .values()
                .any(|record| !record.kept().is_empty())
        {
            bail!("old findings are recorded; --init writes only the first ones");
        }
        gate.check(args)?;
        if args.init() || args.update() {
            return gate.save(args.init());
        }
        for checked in &gate.checked {
            gate.report.weigh(checked, &gate.records, &gate.settings);
        }
        if !gate.report.print() {
            bail!("design rules broken; see above");
        }
        println!("Design rules hold in {} files", gate.checked.len());
        Ok(())
    }

    fn check(&mut self, args: &Args) -> Result<()> {
        let excluded = self.settings.exclude();
        let all = self.workspace.rust_files(excluded)?;
        let tests = TestCode::find(&self.workspace, &all);
        let (files, sheets) = if args.files().is_empty() {
            (all, Sheet::find(&self.workspace, excluded)?)
        } else {
            let sheets = args.files().iter().filter_map(|path| {
                Sheet::of(path)?;
                std::fs::canonicalize(path).ok()
            });
            let files = self.workspace.pick(args.files(), excluded);
            (files, sheets.collect())
        };
        for path in files {
            let Some(owner) = self.workspace.member_of(&path) else {
                continue;
            };
            if tests.contains(&path) || path.starts_with(owner.dir().join("examples")) {
                continue;
            }
            let file = self.workspace.relative(&path);
            match syn::parse_file(&Self::read(&path)?) {
                Ok(parsed) => {
                    let breaches = SourceCheck::check(&parsed, &self.settings);
                    self.checked
                        .push(Checked::new(owner.name(), file, breaches));
                }
                Err(error) => self
                    .report
                    .fail(format!("  {file}: does not parse: {error}")),
            }
        }
        for path in sheets {
            if let Some(sheet) = Sheet::of(&path) {
                let breaches = sheet.check(&Self::read(&path)?, &self.settings);
                let file = self.workspace.relative(&path);
                self.checked
                    .push(Checked::new(Sheet::owner(), file, breaches));
            }
        }
        self.check_manifests();
        self.check_records();
        Ok(())
    }

    fn read(path: &Path) -> Result<String> {
        std::fs::read_to_string(path).with_context(|| format!("cannot read {}", path.display()))
    }

    /// The crates given up that a member still needs.
    fn check_manifests(&mut self) {
        for member in self.workspace.packages() {
            let breaches = member.dependencies().filter_map(|name| {
                let instead = self.settings.crates().get(name)?;
                let what = format!("depends on {name}: {instead}");
                Some(Breach::new(DesignRule::UnwantedCrate, 1, what))
            });
            let file = self.workspace.relative(member.manifest_path());
            let checked = Checked::new(member.name(), file, breaches.collect());
            self.checked.push(checked);
        }
    }

    /// What the repository's own files get wrong.
    fn check_records(&mut self) {
        for (name, record) in &self.records {
            for fault in record.faults() {
                self.report
                    .fail(format!("  nix/design-rules/{name}.json: {fault}"));
            }
        }
        for rule in self.settings.waiting() {
            if !DesignRule::is_known(rule) {
                self.report
                    .fail(format!("  nix/design-rules.json: there is no rule {rule}"));
            }
        }
    }

    /// Records the old findings, wherever their code now is. Only the first
    /// time may a rule's total be more than the record's.
    fn save(mut self, first: bool) -> Result<()> {
        let mut old: BTreeMap<&str, BTreeMap<String, Counts>> = BTreeMap::new();
        for rule in DesignRule::all() {
            let (mut was, mut now) = (0, 0);
            for record in self.records.values() {
                was += record.total(rule);
            }
            for checked in &self.checked {
                let none = Record::default();
                let record = self.records.get(checked.owner()).unwrap_or(&none);
                let count = record.uncovered(checked.file(), rule, checked.of(rule).len());
                if count > 0 {
                    now += count;
                    let files = old.entry(checked.owner()).or_default();
                    let counts = files.entry(checked.file().to_owned()).or_default();
                    counts.insert(rule.name().to_owned(), count);
                }
            }
            if !first && now > was {
                let new = now - was;
                bail!("{now} × {}, {was} recorded: {new} new", rule.name());
            }
            println!("  {}: {now}", rule.name());
        }
        for name in old.keys() {
            self.records.entry((*name).to_owned()).or_default();
        }
        for (name, record) in &mut self.records {
            record.set_old(old.remove(name.as_str()).unwrap_or_default());
            record.save(self.workspace.workspace_root(), name)?;
        }
        Ok(())
    }
}
