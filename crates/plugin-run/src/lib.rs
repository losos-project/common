//! Runs plugins that only have work to do when a system starts.
//!
//! `lososd` on `LosOS` is a daemon that stays and answers requests through
//! its plugins. This loads the same plugins, under the same rules, runs each
//! one's start timer and ends, so nothing is left running as root.

mod job;

pub use job::{Job, Usage};
