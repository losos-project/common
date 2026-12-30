# The cargo-losos-rules crate: `cargo losos-rules`, the code rules and
# clippy's lints over a workspace. The flake exposes it as a package; cargo,
# rustc and clippy come from the PATH it runs on, so they are the ones the
# workspace is built with.
{ lib, rustPlatform }:
rustPlatform.buildRustPackage {
  pname = "cargo-losos-rules";
  inherit ((lib.importTOML ../crates/cargo-losos-rules/Cargo.toml).package) version;
  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ../Cargo.toml
      ../Cargo.lock
      ../crates
    ];
  };
  cargoLock.lockFile = ../Cargo.lock;
  # Cargo writes a cache to its home. In CI, where builds run as root with no
  # sandbox, that would leave /homeless-shelter behind, and Nix then refuses
  # the next build.
  preBuild = "export HOME=$TMPDIR";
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
