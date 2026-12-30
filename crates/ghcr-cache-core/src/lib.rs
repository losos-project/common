//! `ghcr-cache-core`: the proxy's rules without std. The server crate adds
//! the HTTP server and the HTTP client around these.

#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

pub mod artifact;
pub mod closure;
pub mod config;
pub mod counters;
pub mod index;
pub mod keep_alive;
pub mod manifest;
pub mod minutes;
pub mod narinfo;
pub mod registry;
pub mod route;
pub mod store;
mod values;

pub use artifact::Artifact;
pub use closure::{Closure, PathInfo};
pub use config::{Config, NoRepository};
pub use counters::{Counter, Counters};
pub use index::Index;
pub use keep_alive::KeepAlive;
pub use manifest::Manifest;
pub use minutes::Minutes;
pub use narinfo::NarInfo;
pub use registry::{Challenge, Repository};
pub use route::Route;
pub use store::{PostgresAddress, Reply, StoreAddress};
