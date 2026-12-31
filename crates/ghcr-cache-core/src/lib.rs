//! `ghcr-cache-core`: the proxy's rules without std. The server crate adds
//! the HTTP server and the HTTP client around these.

#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

pub mod allowance;
pub mod artifact;
pub mod awake;
pub mod bucket;
pub mod clone;
pub mod closure;
pub mod config;
pub mod counters;
pub mod demand;
pub mod index;
pub mod keep_alive;
pub mod manifest;
pub mod minutes;
pub mod moment;
pub mod narinfo;
pub mod registry;
pub mod route;
pub mod shared_list;
pub mod store;
pub mod stores;
mod values;

pub use allowance::Allowance;
pub use artifact::Artifact;
pub use awake::Awake;
pub use bucket::{BucketAddress, BucketRequest, Listing};
pub use clone::ClonePart;
pub use closure::{Closure, PathInfo};
pub use config::{Config, NoRepository};
pub use counters::{Counter, Counters};
pub use demand::Demand;
pub use index::Index;
pub use keep_alive::KeepAlive;
pub use manifest::Manifest;
pub use minutes::Minutes;
pub use moment::Moment;
pub use narinfo::NarInfo;
pub use registry::{Challenge, Repository};
pub use route::Route;
pub use shared_list::SharedList;
pub use store::{PostgresAddress, Reply, StoreAddress};
pub use stores::Stores;
