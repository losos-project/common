//! The global subscriber a service installs at start.

use std::io::{IsTerminal, stderr};

use tracing_subscriber::EnvFilter;

use crate::Prioritised;
use crate::journal::Journal;

/// Logging to stderr, the way a systemd service's journal stream wants it.
pub struct Stderr;

impl Stderr {
    /// Logs at `RUST_LOG`, else at `default` (an `EnvFilter` directive such
    /// as `info,str0m=warn`), without a time, since the journal stamps its
    /// own. When stderr is the journal's stream, lines start with their
    /// priority. Only a terminal gets colours. Call once, at start.
    pub fn init(default: &str) {
        let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(default));
        let builder = tracing_subscriber::fmt()
            .with_writer(std::io::stderr)
            .without_time()
            .with_env_filter(filter);
        if Journal::named().is_some_and(|journal| journal.is_stderr()) {
            builder
                .with_ansi(false)
                .event_format(Prioritised(
                    tracing_subscriber::fmt::format()
                        .without_time()
                        .with_ansi(false),
                ))
                .init();
        } else {
            builder.with_ansi(Self::coloured()).init();
        }
    }
    /// A terminal, and nobody asked for no colours (`NO_COLOR`).
    fn coloured() -> bool {
        stderr().is_terminal() && std::env::var_os("NO_COLOR").is_none_or(|no| no.is_empty())
    }
}
