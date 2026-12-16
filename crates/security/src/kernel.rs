use crate::{Finding, Observation, Root};

/// The checks that read the running kernel's own state.
pub(crate) struct Kernel<'a> {
    root: &'a Root,
}

impl<'a> Kernel<'a> {
    pub(crate) fn new(root: &'a Root) -> Self {
        Self { root }
    }

    /// Kernel lockdown, which stops root from reading kernel memory.
    ///
    /// The file lists every mode with the active one bracketed, such as
    /// `none [integrity] confidentiality`, so the bracket is the reading.
    pub(crate) fn lockdown(&self) -> Observation {
        let path = "/sys/kernel/security/lockdown";
        let Some(raw) = self.root.read(path) else {
            return Observation::new(Finding::Absent, format!("{path}: absent"));
        };
        let active = raw
            .split_whitespace()
            .find(|word| word.starts_with('['))
            .map(|word| word.trim_matches(['[', ']']));
        let finding = match active {
            Some("integrity" | "confidentiality") => Finding::Met,
            Some(_) => Finding::NotMet,
            None => Finding::Unknown,
        };
        Observation::new(finding, format!("{path}: {raw}"))
    }

    /// Module signature enforcement: the kernel refuses unsigned modules.
    pub(crate) fn module_signing(&self) -> Observation {
        let path = "/sys/module/module/parameters/sig_enforce";
        match self.root.read(path) {
            Some(value) if value == "Y" => Observation::new(Finding::Met, format!("{path}: Y")),
            Some(value) => Observation::new(Finding::NotMet, format!("{path}: {value}")),
            None => Observation::new(Finding::Absent, format!("{path}: absent")),
        }
    }

    /// An IOMMU, without which any DMA-capable device can read all memory.
    pub(crate) fn iommu(&self) -> Observation {
        let units = self.root.entries("/sys/class/iommu");
        if units.is_empty() {
            return Observation::new(Finding::NotMet, "/sys/class/iommu: empty".to_string());
        }
        Observation::new(
            Finding::Met,
            format!("/sys/class/iommu: {}", units.join(", ")),
        )
    }
}
