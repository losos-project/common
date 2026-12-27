# The CI image: a scratch image built from this repo's flake and pinned
# nixpkgs, with no distribution base.
{
  pkgs,
}:
let
  caBundle = "/etc/ssl/certs/ca-bundle.crt";
  contents = [
    pkgs.dockerTools.binSh
    pkgs.dockerTools.usrBinEnv
    pkgs.dockerTools.caCertificates
    pkgs.dockerTools.fakeNss
    pkgs.bash
    pkgs.coreutils
    pkgs.gnugrep
    pkgs.gnused
    pkgs.gawk
    pkgs.findutils
    pkgs.gnutar
    pkgs.gzip
    pkgs.which
    pkgs.git
    pkgs.curl
    pkgs.cacert
    pkgs.gnupg
    pkgs.jq
    pkgs.bun
    pkgs.gh
    pkgs.python3
    pkgs.file
    pkgs.zip
    pkgs.unzip
    pkgs.rsync
    pkgs.zstd
    pkgs.xz
    pkgs.openssl
    pkgs.openssh
    pkgs.flatpak
    pkgs.flatpak-builder
    pkgs.ostree
    pkgs.appstream
    pkgs.squashfsTools
    pkgs.fdroidserver
    pkgs.apksigner
    pkgs.jdk
  ];
in
pkgs.dockerTools.buildLayeredImage {
  name = "ghcr.io/losos-project/common";
  tag = "ci";
  inherit contents;
  extraCommands = ''
    mkdir -p tmp root etc/ssl/certs bin
    chmod 1777 tmp
    chmod 700 root
    ln -sfn ${pkgs.bash}/bin/bash bin/bash
    echo "losos-project/common" > etc/losos-ci-image
  '';
  config = {
    Env = [
      "PATH=${pkgs.lib.makeBinPath contents}:/bin:/usr/bin"
      "SSL_CERT_FILE=${caBundle}"
      "NIX_SSL_CERT_FILE=${caBundle}"
      "CURL_CA_BUNDLE=${caBundle}"
      "GIT_SSL_CAINFO=${caBundle}"
      "HOME=/root"
    ];
    Cmd = [ "bash" ];
    Labels = {
      "org.opencontainers.image.source" = "https://github.com/losos-project/common";
      "org.opencontainers.image.description" =
        "LosOS CI image built from losos-project/common and its pinned nixpkgs";
      "org.opencontainers.image.licenses" = "AGPL-3.0-or-later";
    };
  };
}
