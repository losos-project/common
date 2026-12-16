//! Where an install reads and writes. Every path is the caller's.

use std::path::{Path, PathBuf};

/// The places an install uses, on the live medium and under the mounted
/// target. [`Paths::impermanent`] derives them for a tmpfs root over one
/// persistent volume; each field can be set on its own after that.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Paths {
    /// The random key file on the medium, the volume's `passwordFile` in
    /// the disko layout.
    pub keyfile: PathBuf,
    /// Where a Clevis JWE is staged on the medium.
    pub jwe: PathBuf,
    /// The block device with the LUKS header, where a TPM2 token is
    /// enrolled: the logical volume or partition, not the opened mapping.
    pub luks_device: PathBuf,
    /// Where disko mounts the target root, such as `/mnt`.
    pub mount: PathBuf,
    /// The persistent volume's store and the target's `/nix`, bound before
    /// installing: (source, destination).
    pub store: (PathBuf, PathBuf),
    /// The target's `/etc/keys`, where the bootloader install looks for an
    /// initrd secret. Used only when the initrd carries a key.
    pub initrd_keys: PathBuf,
    /// The keys' directory inside the persistent volume.
    pub persist_keys: PathBuf,
    /// Where the configuration is laid as a git repository inside the
    /// persistent volume, such as `/mnt/persist/etc/nixos`.
    pub config: PathBuf,
}

impl Paths {
    /// The paths for a tmpfs root at `mount` over a volume mounted at
    /// `mount/persist`, which impermanence binds to `/nix`, `/etc/keys` and
    /// `/etc/nixos`. `persist` is the volume's mount point inside the
    /// target (`persist`); the key file keeps its name in both copies.
    #[must_use]
    pub fn impermanent(mount: &Path, persist: &str, keyfile: &Path, luks: &Path) -> Paths {
        let volume = mount.join(persist);
        let keys = Path::new("etc/keys");
        Paths {
            keyfile: keyfile.to_path_buf(),
            jwe: keyfile.with_file_name("persist.jwe"),
            luks_device: luks.to_path_buf(),
            mount: mount.to_path_buf(),
            store: (volume.join("nix"), mount.join("nix")),
            initrd_keys: mount.join(keys),
            persist_keys: volume.join(keys),
            config: volume.join("etc/nixos"),
        }
    }

    /// The name a staged file keeps in both key directories.
    pub(crate) fn name_of(path: &Path) -> PathBuf {
        path.file_name().map_or_else(PathBuf::new, PathBuf::from)
    }
}
