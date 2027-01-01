//! `cargo losos-rules`: the code rules over every member of the workspace, or
//! over the files named. `--init` records what already breaks them, `--update`
//! lowers that record after a fix, `--bare` builds the `no_std` crates for a
//! target that has no std, `--clippy` runs Clippy with the rules kept here, and
//! `--design` checks the design rules instead.

mod args;
mod attrs;
mod bare;
mod baseline;
mod c_crate;
mod clippy;
mod debt;
mod design;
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
    if args.design() {
        design::DesignGate::run(&args)
    } else {
        gate::Gate::run(&args)
    }
}
