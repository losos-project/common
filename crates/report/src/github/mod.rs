//! Sending a report: GitHub's device flow, then a new issue or a comment on
//! the open one with the same fingerprint.

pub(crate) mod call;
mod issue;
pub(crate) mod refusal;
mod sign_in;

use crate::{Progress, Refusal, Report, Target, Transport};

/// One report on its way to GitHub.
struct Sending<'a, T: Transport + ?Sized, P: FnMut(Progress)> {
    target: &'a Target,
    transport: &'a mut T,
    progress: &'a mut P,
}

impl Target {
    /// Signs in with the device flow, then files `report` with `body` (its
    /// own, or [`Report::with_note`]'s), telling `progress` as it goes.
    ///
    /// # Errors
    /// Why it was not sent, a sentence for the person through `Display`.
    pub fn send<T: Transport + ?Sized, P: FnMut(Progress)>(
        &self,
        report: &Report,
        body: &str,
        transport: &mut T,
        progress: &mut P,
    ) -> Result<(), Refusal> {
        let mut sending = Sending {
            target: self,
            transport,
            progress,
        };
        let token = sending.sign_in()?;
        sending.file(report, body, token)
    }
}
