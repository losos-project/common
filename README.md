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
| `crates/report` (`losos-report-core`): problem reports as GitHub issues, with the text, fingerprints, redaction (secrets through `losos-redact`, then names and addresses) and the device-flow sign-in behind a `Transport` each caller implements | Rust crate, `no_std` | LosOS's `report` plugin and installer; Desktop's `losos-report` and installer |
| [`crates/redact`](crates/redact) (`losos-redact`): finds passwords, keys, cookies and, on a screen, cards, addresses and the like, and hides them; exact for log lines, forgiving for OCR's reading of a screen | Rust crate, `no_std` | `losos-logs` and `losos-report-core`; LosOS's lososd |
| [`crates/public-address`](crates/public-address) (`losos-public-address`): whether an IP address is on the public internet, by IANA's special-purpose registries, for a service that connects where a stranger says; NAT64 and IPv4-mapped addresses are judged by the IPv4 address inside | Rust crate, `no_std`, no dependencies | meant for LosOS's registrar and forum and Desktop's `losos-netd`, which each have a copy |
| [`crates/logs`](crates/logs) (`losos-logs`): a machine's journal for an admin page, read through journalctl and redacted by `losos-redact` before search (never `--grep`), downloads, and the `/internal/logs/excerpt` contract that refuses forwarded requests; no web framework, and the sign-in behind a `Gate` each caller implements | Rust crate | LosOS's `losos-logs` |
| `crates/plugin-host` (`losos-plugin-host`): runs WebAssembly plugins loaded only from a sealed, read-only directory, checking every import against the plugin's manifest, with no WASI. The caller names the trusted root and itself, and answers for its own routes and section checks (`Host`). It compiles the plugins, or interprets them where the system refuses memory that is written and then run (`Code`) | Rust crate | LosOS's lososd |
| [`crates/plugin-run`](crates/plugin-run) (`losos-plugin-run`): runs one plugin's start work once and ends, for a system without lososd: loads the plugin through `losos-plugin-host`, runs each timer that has no `every`, and answers with its exit code. It interprets the plugin, so its service can have `MemoryDenyWriteExecute=`. The trusted root and the directory are arguments | Rust program, flake package | Desktop |
| `crates/plugin-sdk` (`losos-plugin`): what a plugin is written against, the host's imports as plain Rust; built for `wasm32-unknown-unknown`, which the flake's gate lints too | Rust crate | LosOS's plugins |
| `wit` (`losos:plugin@0.1.0`): the contract between the plugin host and its plugins; both crates read it through a `wit` link | WIT package | the two crates above |
| [`crates/wit-bindgen`](crates/wit-bindgen) (`losos-wit-bindgen`): wit-bindgen's `generate!` for the plugin crates, with lifted lists and strings rebuilt through a boxed slice instead of `Vec::from_raw_parts` | Rust proc-macro crate | LosOS's plugin crates |
| [`crates/trace`](crates/trace) (`losos-trace`): tracing to stderr, each line prefixed with its syslog priority on a journal stream so journald files it at that priority; plain lines on a pipe or a terminal | Rust crate | LosOS's services, Desktop's |
| [`crates/security`](crates/security) (`losos-security-checks`): twelve checks of a machine's security posture (Secure Boot, TPM, measured boot, encryption, verity, lockdown, module signatures, IOMMU, sysctls), each with the path read and what was there, judged by the caller's `Policy`. A service without the capability a sysctl takes reads it from a copy its unit leaves (`Root::with_copies`) | Rust crate, no dependencies | Desktop's `losos-security` |
| [`crates/machines`](crates/machines) (`losos-machines`): the virtual machines on a computer, whatever runs them: which one is at a vsock address, whose it is, and starting, stopping and plugging devices into it. A machine that a systemd unit of its own runs is read from the record its unit leaves. Desktop has a keeper for the machines people make, asked over the system bus; a computer without one has them in libvirt, through `losos-libvirt`. When it cannot be said for sure who is at an address, the answer is an error, for the caller to refuse | Rust crate | Desktop's portal, token, boxes, backup, label and peripheral services |
| [`crates/grow`](crates/grow) (`losos-grow`): grow a mounted ext4 on LVM, optionally under LUKS, into the volume group's free extents: lvextend with `+`, cryptsetup resize, resize2fs, planned as data | Rust crate | LosOS's `losos-ctl grow` |
| [`crates/credentials`](crates/credentials) (`losos-credentials`): the systemd-creds store: list the registry's credentials without their values, make a new value, seal one a person gives, adopt an older plaintext file; sealing and randomness behind `Seal` and `Entropy` | Rust crate | LosOS's lososd |
| [`crates/unit-watch`](crates/unit-watch) (`losos-unit-watch`): start a job as a systemd-run transient unit, watch it to its exit code and re-attach after the daemon restarts; the outcome goes to the caller's `Record` | Rust crate | LosOS's lososd (rebuilds, backups) |
| [`crates/ghcr-cache`](crates/ghcr-cache) (`losos-ghcr-cache`) and [`crates/ghcr-cache-core`](crates/ghcr-cache-core): a Nix binary cache read from a container registry, one OCI artifact per store path; it stores nothing itself, answers downloads from the registry or with a redirect to its storage or to a bucket of the NARs asked for most, and counts what it held. The repository, address and priority are settings, the first without a default | Rust program, its `no_std` rules, flake package | LosOS's hosted and on-box cache |
| [`crates/sheets-core`](crates/sheets-core) (`losos-sheets-core`): the Sheets formula grammar, parsed once and either compiled to one SQL expression over a sheet's table or evaluated over JSON rows; with `wasm`, the same contract for a browser through wasm-bindgen | Rust crate, also built to wasm32 | LosOS's spreadsheet service and Sheets page |
| [`crates/backup`](crates/backup) (`losos-backup`): the bucket restic backs up to, each field checked as typed, written as the credential file the scripts read and shown to a page without its secret; AWS storage classes with the thaw a restore needs; the run's report and restic's refusals in plain words | Rust crate | LosOS's lososd |
| [`modules/backup`](modules/backup) (`losos.common.backup`): restic backup and restore scripts a system runs as its own jobs: the bucket from a credential, filtered to known names, the password from `RESTIC_PASSWORD_FILE`, paths, excludes, shell hooks to stage databases, open and close an encrypted folder and put staged files back, units stopped and started around a restore | NixOS module. Eval check and a backup and restore round trip in the build sandbox | LosOS |
| [`crates/mdx`](crates/mdx) (`losos-mdx`): MDX and Markdown to sanitized HTML with nothing run: a fixed component set, no expressions or imports, an allowlist over the output, equations as MathML and charts as SVG, Obsidian-style notes and pages of placed blocks; with `wasm`, the same contract for a browser through wasm-bindgen | Rust crate, also built to wasm32 | LosOS's document plugin, Notes, the knowledge bases and Office |
| [`crates/install`](crates/install) (`losos-install-core`): an unattended NixOS install planned as data: disk detection over `lsblk --json`, the key file as 2048 random bytes in 4096 hex characters, TPM2 enrolment with `--tpm2-pcrs=` or a Clevis policy over Tang, disko, the store bind, the key copies, `nixos-install` from a flake or an offline closure, and the configuration laid as a git repository; commands run through a `Runner` each system gives | Rust crate | LosOS's `losos-ctl install`; Desktop's offline `losos-installer` |
| [`crates/cargo-losos-rules`](crates/cargo-losos-rules) (`cargo-losos-rules`): `cargo losos-rules`, the code rules over a workspace (methods only, no constants, short docs, no allow, no unsafe, private fields, tests in their own files, `no_std` by default) and `cargo losos-rules --clippy`, clippy with one set of denied lints; each repository keeps the list of its own old findings, which may only fall. `cargo losos-rules --design` holds the design rules and finds what is hardcoded | Rust crate, Cargo subcommand and flake package | this repo's gate, LosOS, Desktop |
| `modules/branding`: the salmon, the palette, the boot pictures (drawn from the system's own `mark`), a Plymouth boot screen, a GRUB theme and the start-up sound, as `losos.common.branding`; `lib.branding` for the salmon and palette alone | NixOS module | LosOS, LosOS Desktop |
| [`modules/boot`](modules/boot) (`losos.common.boot`): GRUB on UEFI or BIOS with a removable fallback copy, systemd stage 1 with its kernel modules, TPM2, LVM, the optional latest kernel and an initrd key file | NixOS module. Eval checks in `checks.nix` | LosOS, Desktop |
| [`modules/live-branding`](modules/live-branding) (`losos.common.liveBranding`): what the installer medium calls itself: the distro id, volume label, file name, host name, boot splash, syslinux menu, console banner and os-release, with the name and text as options | NixOS module. Eval checks in `checks.nix` | LosOS's installer ISO |
| [`modules/secure-boot`](modules/secure-boot) (`losos.common.secureBoot`): the installer medium's UEFI loader as an unsigned unified kernel image for `losos-sign-iso`, with the public certificate on the ESP and a stage-1 hash check of the system image against the signed command line | NixOS module. Eval checks in `checks.nix` | LosOS's installer ISO |
| [`modules/startup-sound`](modules/startup-sound) (`losos.common.startupSound`): play the brand's sound once the box is up on every playback device, skipping nightly and upgrade reboots by a shutdown marker | NixOS module. Eval checks in `checks.nix` | LosOS, Desktop |
| [`modules/tls-groups`](modules/tls-groups) (`losos.common.tlsGroups`): nginx's TLS key-exchange groups with X25519MLKEM768 first, then X25519 and the two NIST curves, in HTTP and stream contexts | NixOS module. Eval checks in `checks.nix` | LosOS, Desktop |
| [`modules/boot-assessment`](modules/boot-assessment) (`nixosModules.boot-assessment`) | NixOS module, `losos.common.bootAssessment`: GRUB counts a new generation's tries in its environment block and falls back to the last generation that passed the health gate; `panic=` and an initrd watchdog make a failed start end in a reboot. No systemd-boot or systemd boot counting. Eval, program and GRUB syntax checks; UEFI and BIOS VM tests outside `checks` | LosOS; Desktop once it boots with GRUB |
| [`modules/hardening`](modules/hardening) (`nixosModules.hardening`) | NixOS module, `losos.common.hardening.*`: KSPP kernel command line and sysctls, a module block list that also refuses explicit `modprobe`, lockdown, the IOMMU, BPF JIT hardening, hardened_malloc, and AppArmor, no SMT and USBGuard as opt-ins. Eval checks in `checks.nix` | LosOS, Desktop |
| [`modules/disko`](modules/disko) (`losos.common.disko`): the disk layout as disko devices: tmpfs root, ESP at `/boot`, BIOS boot partition, a persistent volume (one partition or an LVM pool over every disk with a fill percentage, optionally LUKS2) and swap | NixOS module, with disko's | LosOS, Desktop |
| [`modules/impermanence`](modules/impermanence) (`losos.common.impermanence`): the persisted directories and files, the volume needed for boot, and their sources made by numeric id | NixOS module, with impermanence's | LosOS, Desktop |
| [`modules/updates`](modules/updates) (`losos.common.updates`): a scheduled `nixos-rebuild` from `<flake>#<name>`, `--impure` for per-machine files, garbage collection and the boot menu's generation cap | NixOS module | LosOS, Desktop |
| [`modules/factory-wipe`](modules/factory-wipe) (`losos.common.factoryWipe`): the boot-time wipe of a factory reset: a unit before sysinit.target that, when a marker is on the persistent volume, deletes everything under `/persist/var` but a keep-list, empties and removes the listed paths, starts the listed git histories again and overwrites the free space, the marker last | NixOS module. Eval check and a run of the script on a made-up volume | LosOS (erase); Desktop's factory reset |
| [`crates/system`](crates/system) (`losos-system`) and [`modules/system-control`](modules/system-control) (`losos.common.systemControl`): administration without root. `losos-systemd` runs as its own account on the system bus, asks polkit about each caller and then starts, stops, restarts and reloads units or starts the update units; `losos-system` is the command that asks it. The update units are options (`systemd-sysupdate` on Desktop, a rebuild unit on LosOS); `exclusive` makes it the only way to manage units | Rust crate and NixOS module. Eval checks; a VM test outside `checks` | Desktop (replaces `pm system`); LosOS |
| [`modules/nix-cache`](modules/nix-cache) (`losos.common.nixCache`): a local copy of the binary caches. Nix substitutes only from an nginx on loopback that asks LAN peers and then the upstreams and keeps each path on disk under a size cap and a free-space floor; signatures are checked as before. Eval and `nginx -t` checks; a VM test outside `checks` | NixOS module | LosOS, Desktop |
| [`modules/mdns`](modules/mdns) (`losos.common.mdns`): mDNS and DNS-SD through systemd-resolved on every link (NetworkManager's profiles included), the firewall, `.dnssd` services; LLMNR an option. Eval checks; a VM test outside `checks` | NixOS module | LosOS (box and edge), Desktop |
| [`modules/hidden-services`](modules/hidden-services) (`losos.common.hiddenServices`): Tor and I2P addresses for a list of services, given as Nix data or a file another program writes: `losos-hidden-sync` writes a torrc fragment and i2pd tunnels, reloads the daemon and collects the addresses. Eval and sync checks | NixOS module | LosOS (box and edge) |
| [`modules/log-caps`](modules/log-caps) (`losos.common.logCaps`): the journal by size and age, the kubelet's pod logs in k3s and rke2, a size bound on nginx's weekly rule, logrotate for the system's own files, and an age for Nix's build logs. Eval checks | NixOS module | LosOS (box and edge), Desktop |
| [`nix/check-code.ts`](nix/check-code.ts): every code rule in one run: the 200 line limit, the text rules (constants, long comments, silenced lints, em dashes, `node:` modules Bun replaces), lock files and dependencies, `cargo losos-rules`, and that the lists of old findings only get shorter; `.github/scripts/pr-rules.ts` holds the title and description of a pull request. The same files as in LosOS | Bun tools, flake check and workflow `code-rules`, workflow `pr-rules` | this repo, LosOS, Desktop, derisk, mcsapi, every repository that takes `lib.codeChecks` |
| [`tools/sign-iso`](tools/sign-iso): `losos-sign-iso` signs, verifies or shows the UEFI loader inside an installer ISO in place through the El Torito catalog and mtools, so the private key never enters the store | Bun-compiled tool, flake package | LosOS's signed installer ISO |
| [`ci`](ci): a lean Nix base built from scratch out of this flake's pinned nixpkgs, where jobs add their own tools ephemerally with `nix profile add nixpkgs#<pkg>` | OCI image (`buildLayeredImageWithNixDb`), no distribution base | LosOS CI |
| [`modules/vm-base`](modules/vm-base) (`losos.common.vmBase`): lean NixOS VM guest base with cloud-init (NoCloud/CIDATA), auto-growing root, ACPI poweroff, `nix-ld` and pinned `nixpkgs`; packaged as QCOW2 (`vm-image`) and containerDisk OCI image (`vm-container-disk`, `ghcr.io/losos-project/common:vm`). Eval checks | NixOS module + QCOW2 / OCI containerDisk | LosOS T3 Code runtime VMs |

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

For its checks alone (rustfmt, the code rules, Clippy, tests and Nix
formatting over your own source):

```nix
checks.x86_64-linux = common.lib.codeChecks { inherit pkgs; src = self; };
```

For the design rules alone:

```nix
design-rules = common.lib.designCheck { inherit pkgs; src = self; };
```

## A new repository

"Use this template" on GitHub copies this whole repository. Its CI passes as
it is, and the workflows that publish images and pages do nothing in the copy.
In a clone of it run

```sh
bun tools/start/start.ts my-program
```

That removes the shared crates and modules, which a repository takes from here
as a flake input, and leaves the files of [`template`](template): a flake with
the checks, CI, the rules and an example crate. `nix flake init -t
github:losos-project/common` puts the same files into an empty folder.

## Working on it

```sh
nix flake check   # code rules, formatting, every crate's clippy and tests, module checks
nix fmt           # format the Nix files
```

`CLAUDE.md` has the rules every change follows. A change here reaches both
systems only once each moves its pin, so open those two pull requests
together with the one here.
