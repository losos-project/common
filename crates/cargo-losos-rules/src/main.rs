//! `cargo losos-rules`: the code rules over every member of the workspace.
//! With files named it checks only those. `--init` records what already
//! breaks them in nix/cargo-rules.json and nix/rule-debt, `--update` lowers
//! that record after a fix, `--bare` builds the `no_std` crates for a target
//! that has no std, and `--clippy` runs Clippy with the rules kept here.

mod args;
mod attrs;
mod bare;
mod baseline;
mod c_crate;
mod clippy;
mod debt;
mod docs;
mod fields;
mod gate;
mod inline_tests;
mod manifest;
mod member;
mod names;
mod no_std;
mod report;
mod rule;
mod syntax;
mod test_code;
mod workspace;

#[cfg(test)]
mod tests;

fn main() -> anyhow::Result<()> {
    let args = args::Args::parse(std::env::args().skip(1))?;
    gate::Gate::run(&args)
}
