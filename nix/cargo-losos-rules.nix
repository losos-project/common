# The cargo-losos-rules crate: `cargo losos-rules`, the code rules clippy
# cannot check over the workspace. The flake exposes it as a package.
{ lib, rustPlatform }:
rustPlatform.buildRustPackage {
  pname = "cargo-losos-rules";
  version = "0.1.0";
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
    "cargo-losos-rules"
  ];
  cargoTestFlags = [
    "-p"
    "cargo-losos-rules"
  ];
  meta.mainProgram = "cargo-losos-rules";
}
