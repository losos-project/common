# The losos-ghcr-cache crate: the Nix cache proxy over a container registry.
# The flake exposes it as a package; the system that runs it names the
# registry's repository in LOSOS_GHCR_CACHE.
{
  lib,
  rustPlatform,
  cacert,
}:
rustPlatform.buildRustPackage {
  pname = "losos-ghcr-cache";
  inherit ((lib.importTOML ../crates/ghcr-cache/Cargo.toml).package) version;
  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ../Cargo.toml
      ../Cargo.lock
      ../crates
    ];
  };
  cargoLock.lockFile = ../Cargo.lock;
  # The C libraries come from the crates Cargo.lock names, as in `cargo test`;
  # nixpkgs' hook would link its own copies, which may not match the bindings.
  dontCargoUseSystemLibs = true;
  # The proxy reads the certificates when it starts, in its tests too.
  env.SSL_CERT_FILE = "${cacert}/etc/ssl/certs/ca-bundle.crt";
  # Cargo writes a cache to its home. In CI, where builds run as root with no
  # sandbox, that would leave /homeless-shelter behind, and Nix then refuses
  # the next build.
  preBuild = "export HOME=$TMPDIR";
  cargoBuildFlags = [
    "-p"
    "losos-ghcr-cache"
  ];
  cargoTestFlags = [
    "-p"
    "losos-ghcr-cache"
    "-p"
    "ghcr-cache-core"
  ];
  meta.mainProgram = "losos-ghcr-cache";
}
