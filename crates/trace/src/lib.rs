//! How a service writes its own log lines under systemd.
//!
//! Under systemd a service's stderr is a journal stream, and every line of
//! it lands at the stream's one priority, info. A reader that filters by
//! priority (`journalctl --priority`) would never see an error there.
//! journald reads a `<N>` syslog prefix at the start of a line as that
//! line's priority and strips it, so on a journal stream each event starts
//! with its level's: `<3>` for an error, `<4>` for a warning. A program whose
//! stderr is a pipe or a terminal writes plain lines, also under a service.
//!
//! [`Stderr::init`] is the one call a service makes at start; [`Priority`]
//! and [`Prioritised`] are the parts, for a caller that builds its own
//! subscriber.

mod format;
mod journal;
mod priority;
mod stderr;

pub use format::Prioritised;
pub use priority::Priority;
pub use stderr::Stderr;
