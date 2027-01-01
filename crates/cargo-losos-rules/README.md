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
cargo losos-rules --design             # the design rules; also FILE..., --update, --init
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

## The design rules

`--design` is a run of its own, so a repository can hold the design rules and
not yet the code rules. It reads the Rust code without its tests, and the
strings and styles of JavaScript, TypeScript, Python and CSS.

| Rule | What it finds | Instead |
| ---- | ------------- | ------- |
| `gray-text` | the theme's muted colour, `Color::Muted`, `.dim()`, a text colour made to fade | the text colour; an app's description, a disabled item and the hint in an empty field have one widget each |
| `fixed-size` | a number in `px` or rems for a gap, padding, margin, height or letter size; `gap_2()`, `text_sm()` | `Measure::space`, `Measure::text`, `Measure::control`, which are smaller without a touchscreen |
| `fixed-color` | `rgb(0x..)`, `hsla(0.1, ..)`, `gpui::white()`, `"#rrggbb"`; in CSS, a colour outside a custom property | the theme |
| `fixed-font` | `font_family("..")`; in CSS, a font outside a custom property | the theme |
| `bare-scroll` | `overflow_y_scroll()` and the like | `ScrollArea`, which shows its bar |
| `own-frame` | `border_1()`, `shadow_md()` | nothing; a warning and a field get theirs from the kit |
| `tick-box` | `Checkbox`, `Role::CheckBox`, `IconName::Check`, a "✓" or the icon `object-select` in a string | `Switch`; a dot for the chosen one of several and for a finished step |
| `hardcoded-address` | a URL with its host, an IP address | a setting, or what the system says |
| `hardcoded-path` | an absolute path, but for `/proc`, `/sys`, `/dev` and files like `/etc/os-release` that are in one place everywhere | a setting, XDG, systemd's directories, `PATH` |
| `hardcoded-name` | a name from the list of the repository | what the list says |
| `unwanted-crate` | a dependency the repository gave up | what the list says |

`nix/design-rules.json` has what only the repository can say. The check runs in
`lib.codeChecks` where this file exists.

```json
{
  "exclude": ["crates/vendored/"],
  "names": { "flathub": "ask Flatpak which remotes there are" },
  "crates": { "egui": "the interface is GPUI" }
}
```

A rule named under `waiting`, with what it waits for, only informs.

`nix/design-rules/<crate>.json` has what may break a rule. `old` was there when
the rules came: a count may fall and never rise, and `--update` lowers it and
follows code that moved. `allowed` is what a rule does not mean, with the
reason, for a file or a folder; without `most` it holds for any number. Scripts
and styles are in `scripts.json`.

```json
{
  "allowed": {
    "crates/kit/src/hint.rs": {
      "gray-text": { "why": "the hint in an empty field", "most": 1 }
    }
  },
  "old": { "crates/kit/src/page.rs": { "fixed-size": 4 } }
}
```

What no program can judge, such as whether a question belongs in a dialog, is
not here.

## Installing

From the flake, `common.packages.${system}.cargo-losos-rules`, or without Nix:

```sh
cargo install --locked --git https://github.com/losos-project/common --rev <commit> cargo-losos-rules
```
