//! The `http` import: requests to the manifest's endpoints, made with curl.
//!
//! curl, not an HTTP crate: it speaks Unix sockets and the system's CA
//! bundle, and a body read off its stdout streams for free. The URL is
//! checked against the manifest before curl starts; redirects are off, so
//! an endpoint cannot hand the plugin on to another host.

mod allow;
mod exchange;
mod send;

pub use allow::{Endpoints, Target};
pub use exchange::{Exchange, Head};
