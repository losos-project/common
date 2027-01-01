# The losos-plugin-run crate: runs plugins that have work at a system's start
# and no requests to answer. The system that runs it names the trusted root
# and the directory with the plugins.
{ lib, rustPlatform }:
rustPlatform.buildRustPackage {
  pname = "losos-plugin-run";
  inherit ((lib.importTOML ../crates/plugin-run/Cargo.toml).package) version;
  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ../Cargo.toml
      ../Cargo.lock
      ../crates
      # crates/plugin-host/wit links to it.
      ../wit
    ];
  };
  cargoLock.lockFile = ../Cargo.lock;
  cargoBuildFlags = [
    "-p"
    "losos-plugin-run"
  ];
  cargoTestFlags = [
    "-p"
    "losos-plugin-run"
  ];
  meta.mainProgram = "losos-plugin-run";
}
