//! The command line.

use std::path::PathBuf;

use anyhow::{Result, bail};

/// What becomes of the record of old findings.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Recording {
    /// It is compared with what is there now.
    #[default]
    Compared,
    Lowered,
    Begun,
}

/// What the command line asked for.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Args {
    recording: Recording,
    bare: bool,
    design: bool,
    clippy: Option<Vec<String>>,
    files: Vec<PathBuf>,
}

impl Args {
    pub(crate) fn update(&self) -> bool {
        self.recording == Recording::Lowered
    }

    pub(crate) fn init(&self) -> bool {
        self.recording == Recording::Begun
    }

    pub(crate) fn bare(&self) -> bool {
        self.bare
    }

    /// Whether the design rules are asked for, and not the code rules.
    pub(crate) fn design(&self) -> bool {
        self.design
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
                "--update" => parsed.recording = Recording::Lowered,
                "--init" => parsed.recording = Recording::Begun,
                "--bare" => parsed.bare = true,
                "--design" => parsed.design = true,
                "--clippy" => {
                    parsed.clippy = Some(args.by_ref().map(|(_, arg)| arg).collect());
                }
                flag if flag.starts_with("--") => bail!(
                    "unknown flag {flag}\nusage: cargo losos-rules [--design] [--update | --init | --bare | --clippy [CARGO ARGS...]] [FILE...]"
                ),
                file => parsed.files.push(PathBuf::from(file)),
            }
        }
        let whole =
            parsed.recording != Recording::Compared || parsed.bare || parsed.clippy.is_some();
        if whole && !parsed.files.is_empty() {
            bail!("--update, --init, --bare and --clippy take no files");
        }
        if parsed.design && (parsed.bare || parsed.clippy.is_some()) {
            bail!("--design goes with --update, --init or files");
        }
        Ok(parsed)
    }
}
