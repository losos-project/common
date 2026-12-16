//! A machine's journal for an admin page, shared by `LosOS` and `LosOS`
//! Desktop.
//!
//! [`Journal`] reads through journalctl; [`Redactor`] hides secrets before
//! anything else sees a line, so search runs on redacted text and never as
//! `--grep`. [`Logs`] answers `GET /api/logs`, its download and
//! `GET /internal/logs/excerpt`, with no web framework ([`Request`],
//! [`Reply`]) and the system's sign-in behind [`Gate`].

mod catalogue;
mod entry;
mod files;
mod gate;
mod http;
mod journal;
mod params;
mod pattern;
mod query;
mod redact;
mod service;

pub use catalogue::{Catalogue, Source, Units, Wide};
pub use entry::{Entry, Stamp};
pub use gate::{Access, Gate};
pub use http::{Reply, Request};
pub use journal::{Journal, Page};
pub use params::{Filter, Params};
pub use query::{Limit, Query, Span};
pub use redact::Redactor;
pub use service::Logs;
