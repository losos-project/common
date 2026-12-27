# CI container

The image LosOS CI runs in, so jobs no longer apt-install tools on Ubuntu.
It is based on `debian:trixie-slim` pinned by digest. Ubuntu 24.04 ships
fdroidserver 2.2.1, which fails on newer APKs with an androguard
`ResParserError`; Debian 13 ships 2.4.2, which handles them.

## Toolchain

| Tool | Why |
| ---- | --- |
| fdroidserver 2.4.2 | Scans and publishes the F-Droid repository; 2.4.2 from trixie handles the LosOS APKs |
| default-jdk-headless, apksigner | `keytool` and `jarsigner` for signing, and `apksigner` for verification, pulled in with fdroidserver |
| flatpak, ostree, appstream | Builds and updates the Flatpak repository |
| gnupg | Signs the F-Droid and Flatpak repository metadata |
| bun 1.4.2 | The version LosOS pins, copied from the official image |
| gh, jq | Drive GitHub releases and inspect JSON in scripts |
| curl, git, tar, zip, unzip, rsync, zstd, xz-utils, file, openssl, openssh-client, squashfs-tools, python3, ca-certificates | General scripting, archives, transport and AppImage work |

## Using it in a workflow

```yaml
jobs:
  fdroid:
    runs-on: ubuntu-latest
    container: ghcr.io/losos-project/common/ci:latest
```

The runner VM is still GitHub's Ubuntu host, but every step runs inside this
Debian image, so `apt` packages come from Debian.

## Publishing

`.github/workflows/ci-image.yml` builds the image on pull requests without
pushing. On pushes to `main`, the weekly schedule and `workflow_dispatch` it
publishes `ghcr.io/losos-project/common/ci` for `linux/amd64` and
`linux/arm64`, tagged `latest` and `sha-<commit>`.

A newly created GHCR package is private until its visibility is set to
public, so consumers in other repositories can pull it only after that.

## Local build

```sh
docker build -f ci/Dockerfile ci
```
