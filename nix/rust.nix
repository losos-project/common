# The workspace's gate: rustfmt, clippy with warnings denied, and the tests,
# in one derivation so a check never passes on a stale build of another.
# The plugin SDK (crates/plugin-sdk) is also linted for wasm32, the target
# plugins are built for, where its bindings export and import for real.
# losos-mdx and losos-sheets-core are also linted for wasm32 with their
# `wasm` feature, the
# browser build whose exports only exist there.
{ pkgs, self }:
pkgs.rustPlatform.buildRustPackage {
  pname = "losos-common-rust";
  version = "0";
  src = self;
  cargoLock.lockFile = "${self}/Cargo.lock";
  nativeBuildInputs = [
    pkgs.clippy
    pkgs.rustfmt
  ];
  buildPhase = ''
    runHook preBuild
    cargo fmt --all --check
    cargo clippy --workspace --all-targets --offline -- -D warnings
    cargo clippy -p losos-plugin --target wasm32-unknown-unknown --offline -- -D warnings
    cargo clippy -p losos-mdx --features wasm --target wasm32-unknown-unknown --offline -- -D warnings
    cargo clippy -p losos-sheets-core --features wasm --target wasm32-unknown-unknown --offline -- -D warnings
    runHook postBuild
  '';
  checkPhase = ''
    runHook preCheck
    cargo test --workspace --offline
    runHook postCheck
  '';
  installPhase = "touch $out";
}
