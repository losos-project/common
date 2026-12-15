# LosOS common

Code that [LosOS](https://github.com/dasmatus/losos), the stateless home
server appliance, and [LosOS Desktop](https://github.com/losos-project/desktop),
the image-based desktop, share.

The two systems are built differently. LosOS is a NixOS that rebuilds
itself from a flake: a tmpfs root, an encrypted `/persist` and
`nixos-rebuild`. Desktop is an image: a read-only, verity-checked `/usr` in
A/B slots that systemd-sysupdate replaces. What lives here works under both
models. Where the systems differ, it takes an option instead of guessing.

## What is here

| Part | Kind | Used by |
| ---- | ---- | ------- |
| [`crates/edge-path`](crates/edge-path) (`losos-edge-path`): which edge proxy to use | Rust crate | LosOS's lososd, Desktop's network machine |
| [`crates/report`](crates/report) (`losos-report-core`): problem reports as GitHub issues, with redaction and the device-flow sign-in behind a `Transport` | Rust crate, `no_std` | LosOS's report plugin and installer, Desktop's `losos-report` and installer |
| [`modules/branding`](modules/branding) (`losos.common.branding`): the salmon, palette, boot pictures, Plymouth plumbing and start-up sound; `lib.branding` outside NixOS | NixOS module | LosOS, Desktop |
| [`modules/hardening`](modules/hardening) (`losos.common.hardening`): kernel command line, sysctls, module block list, lockdown, IOMMU, BPF, hardened_malloc, and opt-ins | NixOS module | LosOS, Desktop |

## Using it

As a flake input, following the system's own nixpkgs:

```nix
inputs.common = {
  url = "git+https://github.com/losos-project/common?shallow=1";
  inputs.nixpkgs.follows = "nixpkgs";
};
```

Then import what you need from `common.nixosModules`. Rust crates are git
dependencies pinned to a commit:

```toml
losos-edge-path = { git = "https://github.com/losos-project/common", rev = "<commit>" }
```

## Working on it

```sh
nix flake check   # line gate, formatting, every crate's clippy and tests, module checks
nix fmt           # format the Nix files
```

`CLAUDE.md` has the rules every change follows. A change here reaches both
systems only once each moves its pin, so open those two pull requests
together with the one here.
