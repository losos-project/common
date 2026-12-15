//! What the machine and the image are, for the report's System table.

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write;

/// The text of the files a [`System`] is read from. The caller reads them;
/// a file it could not read is empty.
#[derive(Debug, Clone, Default)]
pub struct SystemFiles {
    pub os_release: String,
    pub cpuinfo: String,
    pub meminfo: String,
    /// `/sys/class/dmi/id/sys_vendor` and `product_name`.
    pub vendor: String,
    pub product: String,
    /// `/proc/sys/kernel/osrelease`.
    pub kernel: String,
    /// Whether `/sys/firmware/efi` exists.
    pub efi: bool,
}

/// `/proc/meminfo`'s text.
pub struct Meminfo<'a>(pub &'a str);

impl Meminfo<'_> {
    /// One `Name:   123 kB` field, in KiB.
    #[must_use]
    pub fn field(&self, name: &str) -> Option<u64> {
        self.0.lines().find_map(|l| {
            let rest = l.strip_prefix(name)?.strip_prefix(':')?;
            rest.trim().trim_end_matches("kB").trim().parse().ok()
        })
    }

    /// `MemTotal` as `3.8 GiB`.
    #[must_use]
    pub fn total(&self) -> Option<String> {
        let tenths = (self.field("MemTotal")? * 10 + 524_288) / 1_048_576;
        Some(format!("{}.{} GiB", tenths / 10, tenths % 10))
    }
}

/// An os-release file's text.
pub struct OsRelease<'a>(pub &'a str);

impl OsRelease<'_> {
    /// The release: `IMAGE_VERSION`, which both systems stamp, else
    /// `VERSION_ID`.
    #[must_use]
    pub fn version(&self) -> Option<String> {
        self.field("IMAGE_VERSION")
            .or_else(|| self.field("VERSION_ID"))
    }

    fn field(&self, key: &str) -> Option<String> {
        self.0
            .lines()
            .find_map(|l| l.strip_prefix(key)?.strip_prefix('='))
            .map(|v| v.trim().trim_matches('"').to_owned())
            .filter(|v| !v.is_empty())
    }
}

impl SystemFiles {
    /// The processor's name and its threads: `Intel N100 (4 threads)`.
    fn cpu(&self) -> String {
        let name = self
            .cpuinfo
            .lines()
            .find_map(|l| {
                let (key, value) = l.split_once(':')?;
                matches!(key.trim(), "model name" | "Model" | "Hardware")
                    .then(|| value.trim().to_owned())
            })
            .unwrap_or_default();
        match self
            .cpuinfo
            .lines()
            .filter(|l| l.starts_with("processor"))
            .count()
        {
            0 => name,
            threads => format!("{name} ({threads} threads)"),
        }
    }
}

/// The rows of the System table.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct System {
    /// The release and the architecture: `v0.6.1, x86_64`.
    pub release: String,
    pub firmware: String,
    pub machine: String,
    pub cpu: String,
    pub memory: String,
    pub kernel: String,
}

impl System {
    /// The table's rows from the files' text; `arch` is the build's.
    #[must_use]
    pub fn from_files(files: &SystemFiles, arch: &str) -> Self {
        let machine = [files.vendor.trim(), files.product.trim()]
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(" ");
        Self {
            release: OsRelease(&files.os_release)
                .version()
                .map_or_else(|| arch.to_owned(), |version| format!("{version}, {arch}")),
            firmware: if files.efi { "UEFI" } else { "BIOS" }.to_owned(),
            machine,
            cpu: files.cpu(),
            memory: Meminfo(&files.meminfo).total().unwrap_or_default(),
            kernel: files.kernel.trim().to_owned(),
        }
    }

    /// The System table, in Markdown, with a row for each of `extra` after
    /// the machine's own. An empty value leaves its row out.
    #[must_use]
    pub fn table(&self, extra: &[(&str, &str)]) -> String {
        let mut table = "### System\n\n| | |\n| --- | --- |\n".to_owned();
        let rows = [
            ("LosOS", self.release.as_str()),
            ("Firmware", &self.firmware),
            ("Machine", &self.machine),
            ("CPU", &self.cpu),
            ("Memory", &self.memory),
            ("Kernel", &self.kernel),
        ];
        for (name, value) in rows.iter().chain(extra).filter(|(_, v)| !v.is_empty()) {
            let _ = writeln!(table, "| {name} | {} |", value.replace('|', "\\|"));
        }
        table
    }
}
