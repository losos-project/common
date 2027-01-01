//! A host for WebAssembly plugins: components that do a daemon's work.
//!
//! The daemon keeps what a plugin must not decide for itself: its listener,
//! who a caller is and which section of its route table a route is in. Each
//! area of its API is a plugin: a component written against `wit/` and a
//! manifest that lists its routes and everything its imports may touch.
//!
//! * **Where from.** Only a sealed, read-only directory under one trusted
//!   root ([`Trust`]). Anything writable or outside it, and loading fails.
//! * **What with.** No WASI: a plugin has no files, clock or sockets of its
//!   own. Every import checks the [`Manifest`] first.
//! * **How long, how much.** One fresh instance per call; linear memory
//!   capped by `limits.memoryMiB`, and an epoch deadline that traps a call
//!   past `limits.timeoutSecs`.
//!
//! What differs between systems is the caller's: the trusted root, the
//! daemon's name, and its own routes and section checks ([`Host`]).

mod bindings;
mod bound;
mod error;
mod exec;
mod files;
mod imports;
mod manifest;
mod net;
mod route;
mod runtime;
mod trust;
mod units;

/// The types of `wit/` as the host sees them.
pub mod wit {
    pub use crate::bindings::losos::plugin::types::{
        Caller, Error, Person, Principal, Request, Response,
    };
    pub use crate::bindings::losos::plugin::{
        cache, clock, config, dispatch, exec, files, http, jobs, lock, log, random, types, units,
    };
}

pub use bound::{Bound, Wait};
pub use error::{LoadError, LoadResult};
pub use exec::Runner;
pub use files::{Allowed, Files};
pub use imports::{BodyStream, Cache, HostState, LockGuard, Locks, NamedLock};
pub use manifest::{
    Access, Env, ExecRule, Expand, FileRoot, Limits, Manifest, Route, Rules, Timer, Units,
};
pub use net::{Endpoints, Exchange, Head, Target};
pub use route::Pattern;
pub use runtime::{Code, Host, Inner, Loaded, Matched, Runtime};
pub use trust::{Found, Trust};
pub use units::UnitGrant;
