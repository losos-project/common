# What this is

Read `README.md` first.

# Rules

- Every source file stays within 200 lines. Split by purpose, never
  mechanically.
- Rust: one Cargo workspace; no unsafe code; Clippy through
  `cargo losos-rules --clippy --workspace --all-targets`, with no `allow`
  attributes and no lint table in a `Cargo.toml`; every function a method
  (main and tests exempt); enums, not constants; private struct fields; doc
  comments at most five lines; tests in their own files; `no_std` unless the
  crate's `[package.metadata.losos] std` says why; no dependency that is not
  needed.
- Lint only with Cargo and Bun. No other linters or type checkers.
- Conventional Commits.
- Run `nix fmt` and `nix flake check` before pushing; CI runs the same and is
  not to be skipped.
- Pull requests follow `.github/pull_request_template.md`, every section
  filled.
