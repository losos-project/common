# The CI image: a lean self-hosted Nix base built from this repo's flake
# and pinned nixpkgs, with no distribution base. Jobs add their own tools
# ephemerally with nix profile add.
{
  pkgs,
}:
let
  losos-ghcr-cache = pkgs.callPackage ./ghcr-cache.nix { };
  caBundle = "/etc/ssl/certs/ca-bundle.crt";
  isAarch64 = pkgs.stdenv.hostPlatform.isAarch64;
  linkerDir = if isAarch64 then "lib" else "lib64";
  linkerName = if isAarch64 then "ld-linux-aarch64.so.1" else "ld-linux-x86-64.so.2";
  tools = [
    pkgs.nix
    pkgs.bashInteractive
    pkgs.coreutils
    pkgs.gnugrep
    pkgs.gnused
    pkgs.gawk
    pkgs.findutils
    pkgs.which
    pkgs.gnutar
    pkgs.gzip
    pkgs.xz
    pkgs.zstd
    pkgs.git
    pkgs.curl
    pkgs.openssh
    losos-ghcr-cache
    (pkgs.callPackage ./ci-cache.nix { inherit losos-ghcr-cache; })
  ];
  nixConf = pkgs.writeText "ci-nix.conf" ''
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
  '';
  registry = pkgs.writeText "ci-registry.json" ''
    {"version":2,"flakes":[{"from":{"type":"indirect","id":"nixpkgs"},"to":{"type":"path","path":"${pkgs.path}"}}]}
  '';
  gitConfig = pkgs.writeText "ci-gitconfig" ''
    [safe]
        directory = *
    [init]
        defaultBranch = main
    [advice]
        detachedHead = false
  '';
  nixpkgsLink = pkgs.runCommand "ci-nixpkgs-link" { } ''
    mkdir -p $out/etc/nix
    ln -s ${pkgs.path} $out/etc/nix/nixpkgs
  '';
  contents = [
    pkgs.dockerTools.binSh
    pkgs.dockerTools.usrBinEnv
    pkgs.dockerTools.caCertificates
    pkgs.dockerTools.fakeNss
    pkgs.cacert
    pkgs.glibc
    pkgs.stdenv.cc.cc.lib
    pkgs.glibcLocalesUtf8
    nixpkgsLink
  ]
  ++ tools;
in
pkgs.dockerTools.buildLayeredImageWithNixDb {
  name = "ghcr.io/losos-project/common";
  tag = "ci";
  inherit contents;
  extraCommands = ''
    mkdir -p tmp root etc/ssl/certs etc/nix bin
    mkdir -p nix/var/nix/profiles nix/var/nix/gcroots
    mkdir -p root/.local/state/nix/profiles root/.cache root/.config root/.local/share
    mkdir -p ${linkerDir}
    chmod 1777 tmp
    chmod 700 root
    ln -sfn ${pkgs.bashInteractive}/bin/bash bin/bash
    ln -sfn ${pkgs.glibc}/lib/${linkerName} ${linkerDir}/${linkerName}
    echo "losos-project/common" > etc/losos-ci-image
    cp ${nixConf} etc/nix/nix.conf
    cp ${registry} etc/nix/registry.json
    cp ${gitConfig} etc/gitconfig
    if [ -L etc/group ] || [ -f etc/group ]; then
      cp --remove-destination "$(readlink -f etc/group)" etc/group
      chmod 644 etc/group
    fi
    grep -q '^nogroup:' etc/group || echo 'nogroup:x:65534:' >> etc/group
    # Build users, so builds never run as root. A container without the
    # namespaces for the sandbox falls back to unsandboxed builds, and a
    # root build that writes /homeless-shelter makes the next one fail.
    cp --remove-destination "$(readlink -f etc/passwd)" etc/passwd
    chmod 644 etc/passwd
    echo 'nixbld:x:30000:nixbld1,nixbld2,nixbld3,nixbld4,nixbld5,nixbld6,nixbld7,nixbld8' >> etc/group
    for i in 1 2 3 4 5 6 7 8; do
      echo "nixbld$i:x:3000$i:30000:Nix build user $i:/var/empty:/bin/false" >> etc/passwd
    done
  '';
  config = {
    Env = [
      "PATH=/root/.nix-profile/bin:/nix/var/nix/profiles/default/bin:${pkgs.lib.makeBinPath tools}:/bin:/usr/bin"
      "SSL_CERT_FILE=${caBundle}"
      "NIX_SSL_CERT_FILE=${caBundle}"
      "CURL_CA_BUNDLE=${caBundle}"
      "GIT_SSL_CAINFO=${caBundle}"
      "CI=true"
      "LANG=C.UTF-8"
      "LC_ALL=C.UTF-8"
      "TERM=xterm-256color"
      "PAGER=cat"
      "GIT_TERMINAL_PROMPT=0"
      "HOME=/root"
      "USER=root"
      "XDG_CACHE_HOME=/root/.cache"
      "XDG_CONFIG_HOME=/root/.config"
      "XDG_DATA_HOME=/root/.local/share"
      "XDG_STATE_HOME=/root/.local/state"
      "LOCALE_ARCHIVE=${pkgs.glibcLocalesUtf8}/lib/locale/locale-archive"
      "LD_LIBRARY_PATH=${pkgs.glibc}/lib:${pkgs.stdenv.cc.cc.lib}/lib"
    ];
    Cmd = [ "bash" ];
    Labels = {
      "org.opencontainers.image.source" = "https://github.com/losos-project/common";
      "org.opencontainers.image.description" =
        "LosOS CI image: a lean Nix base built from losos-project/common and its pinned nixpkgs";
      "org.opencontainers.image.licenses" = "AGPL-3.0-or-later";
    };
  };
}
