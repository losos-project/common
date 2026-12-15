//! Problem reports as GitHub issues, shared by `LosOS` and `LosOS` Desktop.
//!
//! What a report says, the fingerprint that makes the same problem on many
//! machines one issue, what redaction takes out, and GitHub's device-flow
//! sign-in and issue filing. No I/O: each caller reaches GitHub through its
//! own [`Transport`] and reads its own machine into [`SystemFiles`].
//!
//! GitHub opens an issue only for a signed-in account, and a token in an
//! image would be anyone's who downloads it. So the person signs in with the
//! device flow ([`Target::send`]): GitHub hands out a short code, the caller
//! shows it, and the person enters it on a phone or another computer. The
//! token lives in memory for that one report.
#![no_std]

extern crate alloc;

mod address;
mod failure;
mod github;
mod lines;
mod redact;
mod report;
mod system;
mod target;
mod text;

pub use failure::{Failure, Section};
pub use github::call::{Call, FormFields, Progress, Transport};
pub use github::refusal::Refusal;
pub use lines::LogLines;
pub use report::{Limit, Report, Source};
pub use system::{Meminfo, OsRelease, System, SystemFiles};
pub use target::Target;
pub use text::ReportText;
