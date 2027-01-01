# A workspace's gate: rustfmt, the code rules, clippy and the tests, in one
# derivation so a check never passes on a stale build of another. The rules
# and clippy's lints are cargo-losos-rules's.
{
  pkgs,
  src,
  lososRules,
  clippy,
  tools ? [ ],
}:
pkgs.rustPlatform.buildRustPackage {
  pname = "rust-checks";
  version = "0";
  inherit src;
  cargoLock = {
    lockFile = "${src}/Cargo.lock";
    allowBuiltinFetchGit = true;
  };
  # The C libraries come from the crates Cargo.lock names, as in `cargo test`;
  # nixpkgs' hook would link its own copies, which may not match the bindings.
  dontCargoUseSystemLibs = true;
  # Programs that speak TLS read the certificates when they start, in a test too.
  env.SSL_CERT_FILE = "${pkgs.cacert}/etc/ssl/certs/ca-bundle.crt";
  nativeBuildInputs = [
    pkgs.clippy
    pkgs.rustfmt
    # The plugin host sends its requests through it, in a test too.
    pkgs.curl
  ]
  ++ tools;
  # Cargo writes a cache to its home. In CI, where builds run as root with no
  # sandbox, that would leave /homeless-shelter behind, and Nix then refuses
  # the next build.
  preBuild = "export HOME=$TMPDIR";
  buildPhase = ''
    runHook preBuild
    cargo fmt --all --check
    ${lososRules}
    ${lososRules} --bare
  ''
  + pkgs.lib.concatMapStrings (arguments: ''
    ${lososRules} --clippy ${arguments} --offline
  '') clippy
  + ''
    runHook postBuild
  '';
  checkPhase = ''
    runHook preCheck
    cargo test --workspace --offline
    runHook postCheck
  '';
  installPhase = "touch $out";
}
