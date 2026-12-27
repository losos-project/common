# CI image

The image LosOS CI runs in. It is built from this repository's own flake
and its pinned nixpkgs, starting from an empty filesystem with no
distribution base. Its contents are the Nix store closure of the tools
below plus the few root files a job needs: `/tmp` (mode 1777), `/root`,
`/etc/ssl/certs`, `/bin/sh`, `/bin/bash`, `/usr/bin/env` and the marker
`/etc/losos-ci-image`.

## Toolchain

Versions come from the flake's pinned nixpkgs.

| Tool | Version | Why |
| ---- | ------- | --- |
| fdroidserver | 2.4.5-unstable-2026-06-11 | Scans and publishes the F-Droid repository; newer than the 2.2.1 on Ubuntu 24.04 that fails on `losos-android-v0.8.0.apk` |
| apksigner | 37.0.0 | Verifies APK signatures |
| jdk (keytool, jarsigner) | 21.0.13.1 | Signs APKs |
| flatpak | 1.18.6 | Builds and updates the Flatpak repository |
| flatpak-builder | 1.4.10 | Builds Flatpak manifests |
| ostree | 2026.2 | Updates the OSTree repository |
| appstream | 1.2.3 | Generates AppStream metadata |
| gnupg | | Signs the F-Droid and Flatpak repository metadata |
| bun | 1.4.5 | Runs the LosOS Bun scripts and tests |
| gh, jq | | Drive GitHub releases and inspect JSON in scripts |
| bash, coreutils, grep, sed, awk, findutils, tar, gzip, which, git, curl, cacert, python3, file, zip, unzip, rsync, zstd, xz, openssl, openssh, squashfs-tools | | General scripting, archives, transport and AppImage work |

## Using it in a workflow

```yaml
jobs:
  fdroid:
    runs-on: ubuntu-latest
    container: ghcr.io/losos-project/common:latest
```

The runner VM is still GitHub's Ubuntu host, but every step runs inside
this image, so its tools come from this repository's nixpkgs rather than
from the runner. In particular, fdroidserver 2.4.5 handles
`losos-android-v0.8.0.apk`, where the 2.2.1 on Ubuntu 24.04 fails.

## Publishing

`.github/workflows/ci-image.yml` builds the image on pull requests without
pushing. On pushes to `main` that touch the image, the weekly schedule and
`workflow_dispatch`, it publishes `ghcr.io/losos-project/common` for
`linux/amd64` and `linux/arm64`, tagged `latest` and `sha-<commit>`. On a
`workflow_dispatch` from another branch, `latest` is not moved.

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
`sha-<commit>` when publishing. The definition uses `buildLayeredImage`;
`nix eval --raw .#packages.x86_64-linux.ci-image.passthru.stream` prints
the streaming variant that writes the same image to stdout.
