//! A directory of fixture files standing in for a machine.

use std::fs;
use std::path::PathBuf;

use losos_security_checks::Root;

pub(crate) struct Machine {
    dir: PathBuf,
}

impl Machine {
    /// A machine where no file exists, which is what a moved sysfs path
    /// looks like.
    pub(crate) fn empty(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("losos-checks-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Self { dir }
    }

    /// A machine with every protection on.
    pub(crate) fn hardened(name: &str) -> Self {
        let machine = Self::empty(name);
        let var = "sys/firmware/efi/efivars/SecureBoot-8be4df61-93ca-11d2-aa0d-00e098032b8c";
        machine.write(var, &[0x06, 0x00, 0x00, 0x00, 0x01]);
        machine.write("sys/class/tpm/tpm0/tpm_version_major", b"2\n");
        machine.write("sys/kernel/security/tpm0/binary_bios_measurements", b"\x00");
        machine.write("sys/block/dm-0/dm/uuid", b"CRYPT-LUKS2-deadbeef-root\n");
        machine.write("sys/block/dm-0/dm/name", b"root\n");
        machine.write("sys/block/dm-1/dm/uuid", b"CRYPT-VERITY-cafe-usr\n");
        machine.write("sys/block/dm-1/dm/name", b"usr\n");
        machine.write(
            "sys/kernel/security/lockdown",
            b"none [integrity] confidentiality\n",
        );
        machine.write("sys/module/module/parameters/sig_enforce", b"Y\n");
        machine.write("sys/class/iommu/dmar0/.keep", b"");
        machine.write("proc/sys/kernel/kptr_restrict", b"2\n");
        machine.write("proc/sys/kernel/dmesg_restrict", b"1\n");
        machine.write("proc/sys/kernel/unprivileged_bpf_disabled", b"2\n");
        machine.write("proc/sys/net/core/bpf_jit_harden", b"2\n");
        machine
    }

    pub(crate) fn write(&self, relative: &str, contents: &[u8]) {
        let path = self.dir.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, contents).unwrap();
    }

    pub(crate) fn remove(&self, relative: &str) {
        let path = self.dir.join(relative);
        if path.is_dir() {
            fs::remove_dir_all(path).unwrap();
        } else {
            fs::remove_file(path).unwrap();
        }
    }

    pub(crate) fn root(&self) -> Root {
        Root::new(&self.dir)
    }
}

impl Drop for Machine {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}
