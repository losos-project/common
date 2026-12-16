//! The storage class of the data packs.

use serde::{Deserialize, Serialize};

/// How AWS stores the data. Only AWS knows the Glacier classes; every other
/// provider gets [`StorageClass::Standard`], which sends no class at all.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum StorageClass {
    /// Whatever the bucket's default is: S3 Standard on AWS.
    #[default]
    Standard,
    /// `GLACIER_IR`: cheaper to keep, read back at once, billed per read.
    GlacierInstant,
    /// `GLACIER`: Glacier Flexible Retrieval, thawed in hours.
    Glacier,
    /// `DEEP_ARCHIVE`: the cheapest, thawed in up to two days.
    DeepArchive,
}

impl StorageClass {
    /// The name AWS and restic use, or `None` for the bucket's default.
    #[must_use]
    pub fn aws_name(self) -> Option<&'static str> {
        match self {
            Self::Standard => None,
            Self::GlacierInstant => Some("GLACIER_IR"),
            Self::Glacier => Some("GLACIER"),
            Self::DeepArchive => Some("DEEP_ARCHIVE"),
        }
    }

    /// Whether a read has to wait for AWS to thaw the data first. Pruning
    /// in such a class then deletes unused packs only and never repacks.
    #[must_use]
    pub fn needs_thaw(self) -> bool {
        matches!(self, Self::Glacier | Self::DeepArchive)
    }
}
