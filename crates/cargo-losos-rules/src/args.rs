//! The command line.

use std::path::PathBuf;

use anyhow::{Result, bail};

/// What the command line asked for.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Args {
    update: bool,
    init: bool,
    bare: bool,
    clippy: Option<Vec<String>>,
    files: Vec<PathBuf>,
}

impl Args {
    pub(crate) fn update(&self) -> bool {
        self.update
    }

    pub(crate) fn init(&self) -> bool {
        self.init
    }

    pub(crate) fn bare(&self) -> bool {
        self.bare
    }

    /// What follows `--clippy`: arguments for `cargo clippy`.
    pub(crate) fn clippy(&self) -> Option<&[String]> {
        self.clippy.as_deref()
    }

    pub(crate) fn files(&self) -> &[PathBuf] {
        &self.files
    }

    /// Reads the arguments after the program; cargo passes `losos-rules`
    /// first when it runs this as `cargo losos-rules`.
    pub(crate) fn parse(args: impl IntoIterator<Item = String>) -> Result<Args> {
        let mut parsed = Args::default();
        let mut args = args.into_iter().enumerate();
        while let Some((index, arg)) = args.next() {
            match arg.as_str() {
                "losos-rules" if index == 0 => {}
                "--update" => parsed.update = true,
                "--init" => parsed.init = true,
                "--bare" => parsed.bare = true,
                "--clippy" => {
                    parsed.clippy = Some(args.by_ref().map(|(_, arg)| arg).collect());
                }
                flag if flag.starts_with("--") => bail!(
                    "unknown flag {flag}\nusage: cargo losos-rules [--update | --init | --bare | --clippy [CARGO ARGS...]] [FILE...]"
                ),
                file => parsed.files.push(PathBuf::from(file)),
            }
        }
        let whole = parsed.update || parsed.init || parsed.bare || parsed.clippy.is_some();
        if whole && !parsed.files.is_empty() {
            bail!("--update, --init, --bare and --clippy take no files");
        }
        Ok(parsed)
    }
}
