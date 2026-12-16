use crate::{Finding, Observation, Root};

/// The checks that read device-mapper targets under `/sys/block`.
pub(crate) struct Storage<'a> {
    root: &'a Root,
}

impl<'a> Storage<'a> {
    pub(crate) fn new(root: &'a Root) -> Self {
        Self { root }
    }

    /// Names of the mappings whose device-mapper UUID starts with `prefix`.
    ///
    /// Read from sysfs, not from cryptsetup, so it works in an initrd and
    /// inside a test fixture.
    fn mappings(&self, prefix: &str) -> Vec<String> {
        let mut names = Vec::new();
        for device in self.root.entries("/sys/block") {
            let uuid = self.root.read(&format!("/sys/block/{device}/dm/uuid"));
            if uuid.is_some_and(|uuid| uuid.starts_with(prefix)) {
                let name = self.root.read(&format!("/sys/block/{device}/dm/name"));
                names.push(name.unwrap_or(device));
            }
        }
        names
    }

    /// Whether any block device is a LUKS mapping (`CRYPT-LUKS2-<uuid>-<name>`).
    pub(crate) fn disk_encryption(&self) -> Observation {
        let found = self.mappings("CRYPT-LUKS");
        if found.is_empty() {
            let text = "/sys/block/*/dm/uuid: no CRYPT-LUKS mapping".to_string();
            return Observation::new(Finding::NotMet, text);
        }
        let text = format!("/sys/block/*/dm/uuid: LUKS mapping(s) {}", found.join(", "));
        Observation::new(Finding::Met, text)
    }

    /// dm-verity on `/usr`: the image is verified block by block as read.
    pub(crate) fn verity_usr(&self) -> Observation {
        let found = self.mappings("CRYPT-VERITY");
        if found.is_empty() {
            let text = "/sys/block/*/dm/uuid: no CRYPT-VERITY mapping".to_string();
            return Observation::new(Finding::NotMet, text);
        }
        let text = format!(
            "/sys/block/*/dm/uuid: verity target(s) {}",
            found.join(", ")
        );
        Observation::new(Finding::Met, text)
    }
}
