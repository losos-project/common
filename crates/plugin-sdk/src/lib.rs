//! Write a plugin for the `LosOS` plugin host (`losos-plugin-host`).
//!
//! A plugin is a WebAssembly component the host loads from its read-only
//! plugin directory. It answers the routes its manifest lists and reaches the
//! machine only through the host's imports, which this crate wraps as plain
//! Rust: [`Fs`], [`exec`], [`Units`], [`http`], [`Lock`], [`Cache`],
//! [`Jobs`], [`Dispatch`], [`Config`], [`Clock`], [`Random`] and [`Log`].
//! The contract itself is `wit/` beside this crate.
//!
//! ```ignore
//! struct Hello;
//!
//! impl losos_plugin::Plugin for Hello {
//!     fn handle(req: losos_plugin::Request) -> losos_plugin::Response {
//!         losos_plugin::Response::json(200, &serde_json::json!({ "hello": req.path }))
//!     }
//! }
//!
//! losos_plugin::export!(Hello);
//! ```
//!
//! One call is one fresh instance: statics start empty every time, so
//! anything that must outlive a call goes in a file, the [`Cache`] or a job.

// The generated bindings name it.
extern crate alloc;

#[doc(hidden)]
pub mod bindings {
    losos_wit_bindgen::generate!({
        world: "plugin",
        path: "wit",
        pub_export_macro: true,
        export_macro_name: "export_bindings",
        default_bindings_module: "losos_plugin::bindings",
        generate_all,
    });
}

use bindings::losos::plugin as wit;

mod caller;
mod error;
mod form;
mod plugin;
mod request;
mod response;
mod state;
mod system;

pub mod exec;
pub mod fs;
pub mod http;
pub mod units;

pub use bindings::losos::plugin::lock::Guard;
pub use caller::{Caller, Person, Principal};
pub use error::{Error, Result};
pub use form::Form;
pub use fs::Fs;
pub use plugin::{Panics, Plugin};
pub use request::Request;
pub use response::Response;
pub use state::{Cache, Dispatch, Jobs, Lock};
pub use system::{Clock, Config, Log, Random};
pub use units::Units;
