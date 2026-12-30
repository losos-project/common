//! The run: which files, the checks over each, the baseline, the verdict.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

use crate::args::Args;
use crate::bare::BareBuild;
use crate::baseline::Baseline;
use crate::c_crate::CCrate;
use crate::clippy::ClippyRun;
use crate::debt::Debt;
use crate::docs::DocCommentCheck;
use crate::fields::OpenFieldCheck;
use crate::inline_tests::InlineTestCheck;
use crate::manifest::ManifestCheck;
use crate::no_std::{CrateRoot, NoStdCheck};
use crate::report::Report;
use crate::syntax::SyntaxCheck;
use crate::test_code::TestCode;
use crate::workspace::Workspace;

/// One run over the workspace or the files named.
pub(crate) struct Gate {
    workspace: Workspace,
    baseline: Baseline,
    report: Report,
}

impl Gate {
    pub(crate) fn run(args: &Args) -> Result<()> {
        let workspace = Workspace::load()?;
        if args.bare() {
            return BareBuild::of(&workspace, |member| {
                member.shipped().any(|target| {
                    target.is_library()
                        && std::fs::read_to_string(target.src_path())
                            .is_ok_and(|text| CrateRoot::new(&text).is_no_std())
                })
            })
            .run();
        }
        if let Some(arguments) = args.clippy() {
            return ClippyRun::new(arguments)?.run(workspace.workspace_root());
        }
        let baseline = if args.init() {
            Baseline::fresh()
        } else {
            Baseline::load(workspace.workspace_root())?
        };
        let mut gate = Gate {
            workspace,
            baseline,
            report: Report::default(),
        };
        gate.check(args.files())?;
        if args.init() {
            return gate.init();
        }
        if args.update() {
            return gate.update();
        }
        if !gate.report.print(&gate.baseline) {
            bail!("cargo losos-rules: code rules broken; see above");
        }
        Ok(())
    }

    /// Lowers the baseline to what the tree holds, moved code included.
    fn update(mut self) -> Result<()> {
        let recorded = self.baseline.recorded().clone();
        let dropped = self.baseline.lower(self.report.found());
        let held = Debt::held(self.workspace.workspace_root())?;
        Debt::follow(&mut self.baseline, &held, &recorded, self.report.found())?;
        self.baseline.save(&self.workspace)?;
        println!("cargo losos-rules: baseline lowered, {dropped} file(s) dropped");
        self.summary();
        Ok(())
    }

    /// Writes the first record: everything this tree breaks today.
    fn init(mut self) -> Result<()> {
        let root = self.workspace.workspace_root();
        if Baseline::path(root).exists() {
            bail!("the baseline exists; --init writes only the first one");
        }
        self.baseline.adopt(self.report.found(), false);
        self.baseline.save(&self.workspace)?;
        self.summary();
        Ok(())
    }

    /// The baseline's size, per rule.
    fn summary(&self) {
        println!("  {} files listed", self.baseline.recorded().len());
        for (rule, count) in self.baseline.totals() {
            println!("  {rule}: {count}");
        }
    }

    fn check(&mut self, named: &[PathBuf]) -> Result<()> {
        let all = self.workspace.rust_files(self.baseline.exclude())?;
        let test_code = TestCode::find(&self.workspace, &all);
        let files = if named.is_empty() {
            all
        } else {
            self.pick(named)
        };
        for path in files {
            self.check_file(&path, test_code.contains(&path))?;
        }
        let root = self.workspace.workspace_root().join("Cargo.toml");
        let text = std::fs::read_to_string(&root)
            .with_context(|| format!("cannot read {}", root.display()))?;
        self.report.add(
            "Cargo.toml (workspace)",
            &ManifestCheck::check_root(&text),
            &self.baseline,
        );
        self.check_members()
    }

    /// Every member's manifest with its crate roots, whatever was named. One
    /// answer per manifest: a second would read as if the first count fell.
    fn check_members(&mut self) -> Result<()> {
        for member in self.workspace.packages() {
            let manifest = member.manifest_path();
            let text = std::fs::read_to_string(manifest)
                .with_context(|| format!("cannot read {}", manifest.display()))?;
            let mut roots = Vec::new();
            for target in member.shipped() {
                let text = std::fs::read_to_string(target.src_path())
                    .with_context(|| format!("cannot read {}", target.src_path().display()))?;
                roots.push(CrateRoot::new(&text).is_no_std());
            }
            let mut findings = ManifestCheck::check(&text, member.calls().is_none());
            if member.calls().is_some() {
                let sources = self.workspace.sources(member, self.baseline.exclude())?;
                findings.extend(CCrate::check(member, &sources));
            }
            findings.extend(NoStdCheck::check(member, &roots));
            let file = self.workspace.relative(manifest);
            self.report.add(&file, &findings, &self.baseline);
        }
        Ok(())
    }

    /// Of the files named, the members' Rust files.
    fn pick(&self, named: &[PathBuf]) -> Vec<PathBuf> {
        let mut files = Vec::new();
        for path in named {
            let Ok(path) = std::fs::canonicalize(path) else {
                continue;
            };
            if self.workspace.member_of(&path).is_some()
                && path.extension().is_some_and(|ext| ext == "rs")
                && !self.workspace.is_excluded(&path, self.baseline.exclude())
                && !path.components().any(|part| part.as_os_str() == "target")
            {
                files.push(path);
            }
        }
        files
    }

    fn check_file(&mut self, path: &Path, in_tests: bool) -> Result<()> {
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("cannot read {}", path.display()))?;
        let file = self.workspace.relative(path);
        let mut findings = DocCommentCheck::check(&text);
        match syn::parse_file(&text) {
            Ok(file) => {
                findings.extend(SyntaxCheck::check(&file, in_tests));
                findings.extend(InlineTestCheck::check(&file, in_tests));
                findings.extend(OpenFieldCheck::check(&file, in_tests));
            }
            Err(error) => self
                .report
                .fail(format!("  {file}: does not parse: {error}")),
        }
        if let Some(member) = self.workspace.member_of(path) {
            CCrate::allow(member, &mut findings);
        }
        self.report.add(&file, &findings, &self.baseline);
        Ok(())
    }
}
