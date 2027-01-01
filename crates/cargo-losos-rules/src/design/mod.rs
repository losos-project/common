//! `cargo losos-rules --design`: how an interface is drawn, and what no code
//! may take for granted. Apart from the code rules, so a repository can hold
//! one and not yet the other; the old findings are in nix/design-rules.

mod calls;
mod files;
mod gate;
pub(crate) mod literal;
mod look;
mod numbers;
pub(crate) mod record;
mod report;
pub(crate) mod rule;
pub(crate) mod script;
pub(crate) mod settings;
mod sizes;
pub(crate) mod source;
pub(crate) mod style;

pub(crate) use gate::DesignGate;
