//! An example of a crate that keeps the rules: no std, methods and no free
//! functions, private fields, and its tests in a file of their own.

#![no_std]

extern crate alloc;

use alloc::{format, string::String};

/// Someone to greet.
pub struct Greeting {
    name: String,
}

impl Greeting {
    #[must_use]
    pub fn new(name: impl Into<String>) -> Greeting {
        Greeting { name: name.into() }
    }

    #[must_use]
    pub fn text(&self) -> String {
        format!("Hello, {}!", self.name)
    }
}
