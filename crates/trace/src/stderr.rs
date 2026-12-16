//! The global subscriber a service installs at start.

use tracing_subscriber::EnvFilter;

use crate::Prioritised;

/// Logging to stderr, the way a systemd service's journal stream wants it.
pub struct Stderr;

impl Stderr {
    /// Logs at `RUST_LOG`, else at `default` (an `EnvFilter` directive such
    /// as `info,str0m=warn`), without a time, since the journal stamps its
    /// own. On a journal stream (`JOURNAL_STREAM` set) lines carry no
    /// colours and start with their priority. Call once, at start.
    pub fn init(default: &str) {
        let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(default));
        let builder = tracing_subscriber::fmt()
            .with_writer(std::io::stderr)
            .without_time()
            .with_env_filter(filter);
        if std::env::var_os("JOURNAL_STREAM").is_some() {
            builder
                .with_ansi(false)
                .event_format(Prioritised(
                    tracing_subscriber::fmt::format()
                        .without_time()
                        .with_ansi(false),
                ))
                .init();
        } else {
            builder.init();
        }
    }
}
