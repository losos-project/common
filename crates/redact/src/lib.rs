//! One text redactor for `LosOS` and `LosOS` Desktop.
//!
//! A [`Redactor`] finds secrets ([`Redactor::find`]) and hides them in a
//! line ([`Redactor::line`]). The [`Source`] says where the text came from:
//! OCR of a screen, which is forgiven its mistakes, or a log line, which is not.
#![no_std]

extern crate alloc;

mod check;
mod clean;
mod found;
mod kind;
mod pattern;
mod pattern_named;
mod pattern_personal;
mod pattern_token;
mod random;
mod redactor;
mod rule;
mod scan;
mod sink;
mod source;

pub use found::Found;
pub use kind::Kind;
pub use redactor::Redactor;
pub use source::Source;
