//! Log lines the journal reads: standard error, each with its priority.

/// How serious a line is, in the numbers systemd reads after `<`.
#[derive(Clone, Copy)]
pub(super) enum Log {
    Warning = 4,
    Info = 6,
}

impl Log {
    pub(super) fn line(self, text: &str) {
        eprintln!("<{}>{text}", self as u8);
    }
}
