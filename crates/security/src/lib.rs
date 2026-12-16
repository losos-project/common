//! OS security posture checks, shared by `LosOS` and `LosOS` Desktop.
//!
//! Twelve checks read sysfs and procfs. Each reports a [`Finding`] with its
//! evidence, the path read and what was there; a caller-chosen [`Policy`]
//! says which findings its system must meet. No D-Bus, no unrooted reads.
mod assessment;
mod catalog;
mod check;
mod describe;
mod expect;
mod finding;
mod firmware;
mod kernel;
mod level;
mod policy;
mod root;
mod storage;
mod sysctl;

pub use assessment::{Assessment, Outcome};
pub use check::Check;
pub use expect::{Expect, Verdict};
pub use finding::{Finding, Observation};
pub use level::Level;
pub use policy::Policy;
pub use root::Root;
