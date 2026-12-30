# The losos-ghcr-cache crate: the Nix cache proxy over a container registry.
# The flake exposes it as a package; the system that runs it names the
# registry's repository in LOSOS_GHCR_CACHE.
{ lib, rustPlatform }:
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
