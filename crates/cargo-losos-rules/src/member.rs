//! One member of the workspace: its folder, manifest, crate roots, and why it
//! needs std or unsafe code.

use std::path::{Path, PathBuf};

use serde::Deserialize;

/// One member crate.
#[derive(Debug, Deserialize)]
pub(crate) struct Member {
    name: String,
    manifest_path: PathBuf,
    targets: Vec<Target>,
    metadata: Option<Metadata>,
    #[serde(default)]
    dependencies: Vec<Dependency>,
}

/// One line of a member's dependency tables.
#[derive(Debug, Deserialize)]
pub(crate) struct Dependency {
    name: String,
    /// `dev` or `build`; none for a normal dependency.
    kind: Option<String>,
}

/// `[package.metadata]`, the table read here.
#[derive(Debug, Default, Deserialize)]
pub(crate) struct Metadata {
    losos: Option<StdNeeds>,
}

/// `[package.metadata.losos]`: why a crate has std, or unsafe code.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) struct StdNeeds {
    /// Why the crate itself needs std.
    std: Option<String>,
    /// The dependency that links std under a crate that is `no_std`.
    std_dependency: Option<String>,
    /// The C library or system interface this crate calls, and does nothing
    /// else.
    #[serde(rename = "unsafe")]
    calls: Option<String>,
}

/// One target of a member: a library, a binary, a test, a build script.
#[derive(Debug, Deserialize)]
pub(crate) struct Target {
    kind: Vec<String>,
    src_path: PathBuf,
}

impl Target {
    pub(crate) fn src_path(&self) -> &Path {
        &self.src_path
    }

    pub(crate) fn is_library(&self) -> bool {
        self.kind.iter().any(|kind| {
            kind == "lib"
                || kind.ends_with("dylib")
                || kind.ends_with("staticlib")
                || kind == "rlib"
        })
    }
}

impl Member {
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    pub(crate) fn manifest_path(&self) -> &Path {
        &self.manifest_path
    }

    pub(crate) fn targets(&self) -> &[Target] {
        &self.targets
    }

    pub(crate) fn dir(&self) -> &Path {
        self.manifest_path.parent().unwrap_or(Path::new(""))
    }

    fn needs(&self) -> Option<&StdNeeds> {
        self.metadata.as_ref()?.losos.as_ref()
    }

    pub(crate) fn std_reason(&self) -> Option<&str> {
        self.needs()?.std.as_deref().map(str::trim)
    }

    pub(crate) fn std_link(&self) -> Option<&str> {
        self.needs()?.std_dependency.as_deref().map(str::trim)
    }

    pub(crate) fn calls(&self) -> Option<&str> {
        self.needs()?.calls.as_deref().map(str::trim)
    }

    /// Whether `name` is a dependency the crate ships with.
    pub(crate) fn depends_on(&self, name: &str) -> bool {
        self.dependencies
            .iter()
            .any(|dependency| dependency.kind.is_none() && dependency.name == name)
    }

    /// Every crate named in a dependency table, for whatever it is needed.
    pub(crate) fn dependencies(&self) -> impl Iterator<Item = &str> {
        self.dependencies
            .iter()
            .map(|dependency| dependency.name.as_str())
    }

    /// Every library and program. A procedural macro runs in the compiler,
    /// and tests, examples and build scripts on the developer's machine.
    pub(crate) fn shipped(&self) -> impl Iterator<Item = &Target> {
        self.targets
            .iter()
            .filter(|target| target.is_library() || target.kind.iter().any(|kind| kind == "bin"))
    }

    pub(crate) fn has_library(&self) -> bool {
        self.targets.iter().any(Target::is_library)
    }
}
