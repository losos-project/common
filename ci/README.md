# CI image

The image LosOS CI runs in. It is a lean self-hosted Nix base built from
scratch from this repository's own flake and its pinned nixpkgs, starting
from an empty filesystem with no distribution base. It holds only the Nix
store closure of the base tools below and the few root files a job needs,
so jobs add their own tools ephemerally instead of baking them in.

The root files are `/tmp` (mode 1777), `/root`, `/etc/ssl/certs`,
`/bin/sh`, `/bin/bash`, `/usr/bin/env`, `/etc/gitconfig`,
`/etc/nix/nix.conf`, `/etc/nix/registry.json`, the dynamic linker
symlink, and the marker `/etc/losos-ci-image`. The image creates
`/nix/var/nix/profiles`, `/nix/var/nix/gcroots` and
`/root/.local/state/nix/profiles`; the first `nix profile add` creates
`/root/.nix-profile` and its `bin` directory on `PATH`.

## Base image

Versions come from the flake's pinned nixpkgs.

| Tool | Why |
| ---- | --- |
| nix | Adds job tools ephemerally with `nix profile add` |
| bash (interactive), coreutils, grep, sed, awk, findutils, which, tar, gzip, xz, zstd | General scripting and archives |
| git, curl, cacert, openssh | Transport and TLS |
| dockerTools shims | `binSh`, `usrBinEnv`, `caCertificates` and `fakeNss` |
| glibc, libstdc++, libgcc_s | Run the GitHub runner's dynamically linked Node |
| [losos-ghcr-cache](../crates/ghcr-cache), losos-ci-cache | Give a job a Nix cache of its own |

The image is built with `buildLayeredImageWithNixDb`, so the Nix database
is valid and already contains the base closure. Nothing else is
preinstalled: no `fdroidserver`, `flatpak`, `bun`, `gh`, `python3` or
`jq`.

## Ephemeral tools

Jobs add the tools they need with `nix profile add`:

```sh
nix profile add nixpkgs#fdroidserver nixpkgs#jq
```

`nixpkgs` is pinned by `/etc/nix/registry.json` to this flake's nixpkgs
source. The source is included in the image itself (the `pkgs.path` store
path is under `/nix/store`), so resolving `nixpkgs#...` needs no
download and uses exactly the pinned revision. Outputs not already in the
store are substituted from the configured binary caches or built with the
tools the job adds.

`/root/.nix-profile/bin` and `/nix/var/nix/profiles/default/bin` are on
`PATH`, so a tool added in one step is visible to later steps in the same
container.

## A Nix cache for the job

When a project's CI publishes what it built to a container registry, a job
reads it with one command before it builds:

```sh
losos-ci-cache ghcr.io/owner/name/nix-cache flake.nix
```

It starts [losos-ghcr-cache](../crates/ghcr-cache) at
`http://127.0.0.1:8787` for the rest of the job and tells Nix to ask it, with
the public keys `flake.nix` names in `nixConfig`. No hosted cache takes part,
and nothing has to be compiled first. Nix then ignores the flake's own
settings, since the caches named there are for people's computers. When the
program does not start, the job warns and Nix asks those after all.

A job that publishes can save the paths in a Postgres afterwards with
`losos-ghcr-cache-list`, for a hosted cache to read when it starts.

## GitHub Actions compatibility

GitHub Actions container jobs run JavaScript actions with the runner's
own Node, mounted under `/__e/node20` or `/__e/node24`. That Node is a
dynamically linked glibc binary that expects the standard dynamic linker:

- x86_64: `/lib64/ld-linux-x86-64.so.2`
- aarch64: `/lib/ld-linux-aarch64.so.1`

The image creates the symlink for its architecture with `pkgs.stdenv`
`hostPlatform`, includes `pkgs.glibc` and `pkgs.stdenv.cc.cc.lib`, and
sets `LD_LIBRARY_PATH` to their `lib` directories. That provides
`libc.so.6`, `libm.so.6`, `libdl.so.2`, `libpthread.so.0`,
`libstdc++.so.6` and `libgcc_s.so.1`, which is what `actions/checkout`
and the other Node actions need. The compatibility path was checked with
the official Node 20 Linux x64 binary copied into the container and run
with its `/lib64/ld-linux-x86-64.so.2` interpreter.

`/etc/gitconfig` sets:

```ini
[safe]
    directory = *
[init]
    defaultBranch = main
[advice]
    detachedHead = false
```

That lets root run git in a mounted workspace owned by another uid, as the
runner does, without a dubious ownership error.

## Environment

The image exports `CI=true`, `LANG=C.UTF-8`, `LC_ALL=C.UTF-8`,
`TERM=xterm-256color`, `PAGER=cat`, `GIT_TERMINAL_PROMPT=0`, `HOME=/root`,
`USER=root`, `XDG_CACHE_HOME=/root/.cache`,
`XDG_CONFIG_HOME=/root/.config`, `XDG_DATA_HOME=/root/.local/share` and
`XDG_STATE_HOME=/root/.local/state`. `SSL_CERT_FILE`,
`NIX_SSL_CERT_FILE`, `CURL_CA_BUNDLE` and `GIT_SSL_CAINFO` point at
`/etc/ssl/certs/ca-bundle.crt`.

The glibc in this image has `C.UTF-8` built in, so no `LOCALE_ARCHIVE` is
needed and the locale does not warn on stderr.

## nix.conf

`/etc/nix/nix.conf` is written in the image with:

```ini
experimental-features = nix-command flakes
sandbox = true
sandbox-fallback = true
filter-syscalls = false
build-users-group = nixbld
max-jobs = auto
cores = 0
warn-dirty = false
fallback = true
connect-timeout = 10
stalled-download-timeout = 30
http-connections = 50
accept-flake-config = true
keep-outputs = false
```

The sandbox is on, with sandbox-fallback because containers usually lack
the namespaces Nix needs; a privileged container can use it. The syscall
filter is off because containers usually lack the seccomp setup Nix needs.
`build-users-group = nixbld` runs
builds as the image's nixbld users rather than as root, because a root
build without a sandbox that writes `/homeless-shelter` makes the next
build fail, `max-jobs = auto` and
`cores = 0` use the available CPU and memory, and the timeouts and
`http-connections` keep flaky network fetches from hanging a job.
`accept-flake-config = true` lets a flake's own settings work in CI.

## Using it in a workflow

```yaml
jobs:
  build:
    runs-on: ubuntu-latest
    container: ghcr.io/losos-project/common:latest
    steps:
      - uses: actions/checkout@v4
      - run: nix profile add nixpkgs#bun nixpkgs#jq
      - run: bun --version
      - run: jq --version
```

The runner VM is still GitHub's Ubuntu host, but every step runs inside
this image. Jobs install the tools they need with `nix profile add`, and
those tools come from this repository's pinned nixpkgs rather than from
the runner or from the image itself.

Caching `/nix` between jobs is optional. `actions/cache` is not
straightforward for it: a Nix store has hard links, the database and
symlinked profiles, and restoring a partial store cache can race with Nix
or corrupt the database. Prefer the binary cache and Magic Nix Cache used
by the image workflow, or a self-hosted binary cache.

## Workflow

`.github/workflows/ci-image.yml` builds the image on pull requests
without pushing. After installing Nix it enables
`DeterminateSystems/magic-nix-cache-action`, so repeated builds reuse
Nix store paths through the runner cache. The smoke test runs the image
with Docker and checks the scratch image marker, the shell shims, the
dynamic linker path, `nix --version`, `/etc/nix/nix.conf`,
`/etc/nix/registry.json`, that `jq` is absent before `nix profile add`,
that `nix profile add nixpkgs#jq` works and `jq --version` succeeds,
`nix profile list`, git's `safe.directory=*`, `CI=true`, git in a
directory owned by another user, the git, curl and bash versions, and
HTTPS to GitHub.

Every build appends a job summary with the image size from
`docker image inspect`, the tarball size, the target platform, and on
publishing the pushed tag. The merge job appends the multi-arch tags and
the manifest digest.

## Publishing

On pushes to `main` that touch the image, the weekly schedule and
`workflow_dispatch`, it publishes `ghcr.io/losos-project/common` for
`linux/amd64` and `linux/arm64`, tagged `latest` and `sha-<commit>`. On a
`workflow_dispatch` from another branch, `latest` is not moved.

The merge job creates the multi-arch manifest, reads its digest with
`docker buildx imagetools inspect`, and attests it with
`actions/attest-build-provenance`. The provenance attestation names
`ghcr.io/losos-project/common` with the manifest digest and is pushed to
the registry, so consumers can verify where the image came from. The job
has `contents: read`, `packages: write`, `id-token: write` and
`attestations: write`.

A newly created GHCR package is private until its visibility is set to
public, so consumers in other repositories can pull it only after that.

## Local build

```sh
nix build .#ci-image
podman load < result
podman run --rm ghcr.io/losos-project/common:ci bash
```

Use `docker load < result` instead of `podman load` for Docker. The tag
from the flake is `ci`; the workflow retags it to `latest` and
`sha-<commit>` when publishing. The definition uses
`buildLayeredImageWithNixDb`; `nix eval --raw
.#packages.x86_64-linux.ci-image.passthru.stream` prints the streaming
variant that writes the same image to stdout.
