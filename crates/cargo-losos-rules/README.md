# cargo-losos-rules

The Rust rules LosOS, LosOS Desktop and this repository share: the ones
clippy cannot check, and the clippy lints they deny.

```sh
cargo losos-rules                      # the code rules over the workspace
cargo losos-rules FILE...              # the same, for a commit's files
cargo losos-rules --clippy --workspace --all-targets
cargo losos-rules --bare               # build the no_std crates with no std to link
cargo losos-rules --update             # record that old findings went away
cargo losos-rules --init               # first run in a repository
```

## Clippy

`--clippy` runs `cargo clippy` with whatever follows it (`--workspace`,
`-p`, `--features`, `--target`, `--fix`) and denies `warnings`,
`clippy::all`, `clippy::pedantic`, `clippy::perf` and
`clippy::too_many_lines`. The lints are given after the ones a `Cargo.toml`
sets, so a table there cannot loosen them. A `[workspace.lints.clippy]` table
is a finding of its own, and the `clippy.toml` at the root may hold
`doc-valid-idents` and nothing else.

It runs the `cargo-clippy` on the PATH, so the lints are those of the Rust
the repository builds with.

## In a repository

The root `Cargo.toml` has this, and every member `[lints] workspace = true`:

```toml
[workspace.lints.rust]
unsafe_code = "forbid"
```

A repository with old code runs `--init` once. That writes
`nix/cargo-rules.json` and `nix/rule-debt/cargo/`, the findings of each file.
A count may fall and never rise, and a new file must have none. Rules that
otherwise allow no old findings at all (an `allow` attribute, `unsafe`, a
missing `[lints] workspace = true`, a crate with neither `no_std` nor a
reason) are named under `adopting` there until `--update` finds the last one
gone; from then on they hold everywhere.

A crate that needs std says why:

```toml
[package.metadata.losos]
std = "reads files"
```

A small crate that does nothing but call one C library or system interface,
and offers what that does as safe functions, may hold unsafe code. It names what
it calls, and leaves `[lints] workspace = true` out, because that forbids unsafe
code:

```toml
[package.metadata.losos]
unsafe = "libpam"
```

## Installing

From the flake, `common.packages.${system}.cargo-losos-rules`, or without Nix:

```sh
cargo install --locked --git https://github.com/losos-project/common --rev <commit> cargo-losos-rules
```
