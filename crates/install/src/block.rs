//! Block devices from `lsblk --json --bytes`, and which of them to install on.

use serde::Deserialize;

use crate::Refusal;

/// One node of the `lsblk --json` tree. Children are kept so a disk is
/// refused when anything beneath it is mounted, which is what stops an
/// installer erasing the disk it runs from.
#[derive(Debug, Clone, Deserialize)]
pub struct BlockDev {
    /// The kernel name, such as `sda` or `nvme0n1`.
    pub name: String,
    /// Size in bytes (`lsblk --bytes`).
    #[serde(default)]
    pub size: u64,
    /// Whether the device is removable.
    #[serde(default)]
    pub rm: Removable,
    /// `disk`, `part`, `rom`, `loop` and so on.
    #[serde(rename = "type", default)]
    pub dev_type: String,
    /// Where the device is mounted, if anywhere.
    #[serde(default, alias = "mountpoint")]
    pub mountpoints: Mountpoints,
    /// Partitions and mappings beneath it.
    #[serde(default)]
    pub children: Vec<BlockDev>,
}

/// `rm`: a JSON boolean from util-linux 2.39 on, an integer before. Anything
/// else reads as not removable.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Removable(pub bool);

impl<'de> Deserialize<'de> for Removable {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Ok(Removable(match serde_json::Value::deserialize(d)? {
            serde_json::Value::Bool(b) => b,
            serde_json::Value::Number(n) => n.as_i64().unwrap_or(0) != 0,
            _ => false,
        }))
    }
}

/// `mountpoints`: an array that may hold nulls, or the single `mountpoint`
/// string older lsblk prints. Both become the mount points that exist.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Mountpoints(pub Vec<String>);

impl<'de> Deserialize<'de> for Mountpoints {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Ok(Mountpoints(match serde_json::Value::deserialize(d)? {
            serde_json::Value::Array(xs) => xs
                .into_iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect(),
            serde_json::Value::String(s) => vec![s],
            _ => Vec::new(),
        }))
    }
}

impl BlockDev {
    /// Whether this device or anything beneath it is mounted.
    #[must_use]
    pub fn in_use(&self) -> bool {
        !self.mountpoints.0.is_empty() || self.children.iter().any(BlockDev::in_use)
    }
}

/// The `blockdevices` wrapper `lsblk --json` prints.
#[derive(Debug, Clone, Deserialize)]
pub struct Lsblk {
    /// The top-level devices.
    pub blockdevices: Vec<BlockDev>,
}

impl Lsblk {
    /// Parse `lsblk --json --bytes` output.
    ///
    /// # Errors
    /// The JSON error when the text is not lsblk's.
    pub fn parse(text: &str) -> Result<Lsblk, serde_json::Error> {
        serde_json::from_str(text)
    }

    /// Whole disks, not removable, larger than `min_bytes`, with nothing
    /// mounted anywhere beneath them, as `/dev/<name>`.
    #[must_use]
    pub fn candidates(&self, min_bytes: u64) -> Vec<String> {
        self.blockdevices
            .iter()
            .filter(|b| b.dev_type == "disk" && !b.rm.0 && b.size > min_bytes && !b.in_use())
            .map(|b| format!("/dev/{}", b.name))
            .collect()
    }
}

/// Which disks the install covers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Drives {
    /// The ones the person named, in order.
    Named(Vec<String>),
    /// Every candidate ([`Lsblk::candidates`]) over this many bytes.
    Detect {
        /// The smallest disk worth installing on.
        min_bytes: u64,
    },
}

impl Drives {
    /// The disks, in order. An empty answer is a refusal, never an empty
    /// list: a plan with no disk would wipe nothing and say it installed.
    ///
    /// # Errors
    /// [`Refusal::NoDrives`] or [`Refusal::NoCandidates`].
    pub fn resolve(&self, lsblk: &Lsblk) -> Result<Vec<String>, Refusal> {
        match self {
            Drives::Named(ds) if ds.is_empty() => Err(Refusal::NoDrives),
            Drives::Named(ds) => Ok(ds.clone()),
            Drives::Detect { min_bytes } => {
                let found = lsblk.candidates(*min_bytes);
                if found.is_empty() {
                    Err(Refusal::NoCandidates)
                } else {
                    Ok(found)
                }
            }
        }
    }
}
