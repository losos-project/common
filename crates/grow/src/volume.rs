//! The volume being grown and the room it has.

/// The device names of one persistent volume, as the disk layout made them.
///
/// For common's disko module these are `persist.volumeGroup`, the logical
/// volume `persist`, and `persist.encryption.name` when encryption is on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Volume {
    /// The volume group, such as `persist-vg`.
    pub group: String,
    /// The one logical volume in it that holds the filesystem.
    pub logical: String,
    /// The opened LUKS mapping on the logical volume, `None` without LUKS.
    pub mapping: Option<String>,
}

impl Volume {
    /// The logical volume's device, as lvextend wants it.
    #[must_use]
    pub fn logical_path(&self) -> String {
        format!("/dev/{}/{}", self.group, self.logical)
    }

    /// The device the filesystem is on: the mapping, else the volume.
    #[must_use]
    pub fn filesystem_path(&self) -> String {
        self.mapping
            .as_ref()
            .map_or_else(|| self.logical_path(), |name| format!("/dev/mapper/{name}"))
    }
}

/// What the volume group has free before a grow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VgFree {
    /// Free (unallocated) extents in the volume group.
    pub free_extents: u64,
    /// Extent size in bytes, for saying how much that is.
    pub extent_bytes: u64,
}

impl VgFree {
    /// The free space in bytes, saturating: a bogus reading from `vgs`
    /// reports an absurd number, never a small one.
    #[must_use]
    pub fn free_bytes(self) -> u64 {
        self.free_extents.saturating_mul(self.extent_bytes)
    }
}
