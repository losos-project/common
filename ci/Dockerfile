# CI container for LosOS jobs that need Debian's fdroidserver and the
# Flatpak, ostree and appstream tooling.

FROM debian:trixie-slim@sha256:faa19aad47c2bab02ff384beff2e98af8a452d6a089015a639b502e123d48979

LABEL org.opencontainers.image.source="https://github.com/losos-project/common"
LABEL org.opencontainers.image.description="LosOS CI container: Debian trixie with fdroidserver, Flatpak tooling and Bun"
LABEL org.opencontainers.image.licenses="AGPL-3.0-or-later"

ENV DEBIAN_FRONTEND=noninteractive

COPY --from=oven/bun:1.4.2-debian@sha256:4f6e31d1a54d6a3dd312daef655fc998101b5043d52e12592ac293ef04b9bc73 /usr/local/bin/bun /usr/local/bin/bun

RUN ln -s bun /usr/local/bin/bunx \
    && apt-get update \
    && apt-get install -y --no-install-recommends \
        ca-certificates \
        curl \
        git \
        gnupg \
        jq \
        python3 \
        file \
        zip \
        unzip \
        rsync \
        zstd \
        xz-utils \
        tar \
        openssl \
        openssh-client \
        gh \
        flatpak \
        ostree \
        appstream \
        fdroidserver \
        apksigner \
        squashfs-tools \
    && rm -rf /var/lib/apt/lists/*

CMD ["bash"]
