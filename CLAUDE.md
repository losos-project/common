# What this is

Code shared by LosOS (dasmatus/losos) and LosOS Desktop
(losos-project/desktop). Read `README.md` first.

# Rules

- Never assume one system's model. LosOS rebuilds itself with
  `nixos-rebuild --impure` and keeps a tmpfs root; Desktop is an image with
  a verity `/usr` updated by systemd-sysupdate and has no Nix on the
  machine. A difference becomes an option, documented on the option.
- Every source file stays within 200 lines (`tools/check-lines`). Split by
  purpose, never mechanically.
- Rust: one Cargo workspace; `unsafe_code = "forbid"`; clippy `all`,
  `pedantic`, `perf` and `too_many_lines` denied by
  `cargo losos-rules --clippy`, never by a table in a `Cargo.toml`, with no
  `allow` attributes; the other rules held by `cargo losos-rules`; every
  function a method (main and tests exempt); enums, not
  constants; doc comments at most five lines; no dependency that is not
  needed.
- No hardcoding: an address, a path or a name that the system knows is a
  setting or is asked for. `cargo losos-rules --design` holds this and the
  design rules (`crates/cargo-losos-rules/README.md`).
- Lint only with Cargo and Bun. No other linters or type checkers.
- Conventional Commits. No `Co-Authored-By`, `Generated with` or session
  links in commits, PR text or branch names.
- Run `nix fmt` and `nix flake check` before pushing; CI runs the same and
  is not to be skipped.
- Pull requests follow `.github/pull_request_template.md`, every section
  filled.
- Only local or self-hosted services. Nothing here may depend on a hosted
  inference or other external service.

Do not put anything under this line.
