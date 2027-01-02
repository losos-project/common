# What this is

Code shared by LosOS (dasmatus/losos) and LosOS Desktop
(losos-project/desktop). Read `README.md` first.

# Rules

- Never assume one system's model. LosOS rebuilds itself with
  `nixos-rebuild --impure` and keeps a tmpfs root; Desktop is an image with
  a verity `/usr` updated by systemd-sysupdate and has no Nix on the
  machine. A difference becomes an option, documented on the option.
- The code rules are LosOS's. `bun nix/check-code.ts` checks every one of them
  (also the `code-rules` workflow and flake check), and the `pr-rules` workflow
  reads each pull request.
- Every source file stays within 200 lines (`nix/check-lines.ts`). Split by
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
- TypeScript: short doc comments, enums instead of SCREAMING_CASE constants, no
  open fields of a class, tests in test files, and nothing from `node:` that
  Bun has itself. In every text file: no em dash, no link to an agent's
  session, no comment that silences a linter (`nix/check-rules.ts`).
- No film, sound, office document, archive or disk image; one `Cargo.lock`; a
  new dependency only with its reason under `why` in `nix/tree-rules.json`
  (`nix/check-tree.ts`).
- A crate lists another one of the workspace only when its code uses it
  (`nix/check-tree.ts`), and Cargo denies what no member takes from
  `[workspace.dependencies]` (`unused_workspace_dependencies`).
- What was there before is listed in `nix/*.json` and `nix/rule-debt/`. Never
  add to a list or raise a number by hand: `nix/check-baselines.ts` compares
  each with main's. After a cleanup, `--update` writes the lower numbers down.
- Lint only with Cargo and Bun. No other linters or type checkers.
- Conventional Commits. No `Co-Authored-By`, `Generated with` or session
  links in commits, PR text or branch names.
- Run `nix fmt` and `nix flake check` before pushing; CI runs the same and
  is not to be skipped.
- Pull requests follow `.github/pull_request_template.md`, every section
  filled. Try a draft with `bun .github/scripts/pr-rules.ts --file BODY.md
  "TITLE"`.
- What is missing in LosOS Desktop, this repository included, is a checklist in
  losos-project/desktop: `docs/not-done.md`. Name the point your pull request
  finishes. The one that takes the change into desktop ticks its box and leaves
  the point there, once a test, a CI run or an installed system has shown that
  it works.
- Only local or self-hosted services. Nothing here may depend on a hosted
  inference or other external service.

Do not put anything under this line.
