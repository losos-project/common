# The workspace's gate: rustfmt, the code rules, clippy and the tests, in one
# derivation so a check never passes on a stale build of another. The rules
# and clippy's lints are cargo-losos-rules's, built from this same tree.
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
    lososRules() { cargo run --quiet --offline -p cargo-losos-rules -- losos-rules "$@"; }
    lososRules
    lososRules --bare
    lososRules --clippy --workspace --all-targets --offline
    lososRules --clippy -p losos-plugin --target wasm32-unknown-unknown --offline
    lososRules --clippy -p losos-mdx --features wasm --target wasm32-unknown-unknown --offline
    lososRules --clippy -p losos-sheets-core --features wasm --target wasm32-unknown-unknown --offline
    runHook postBuild
  '';
  checkPhase = ''
    runHook preCheck
    cargo test --workspace --offline
    runHook postCheck
  '';
  installPhase = "touch $out";
}
