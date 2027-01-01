# The checks every repository of this family has: rustfmt, the code rules,
# clippy and the tests over its Cargo workspace, every code rule
# (check-code.ts), the formatting of its Nix files, and the design rules in a
# repository with a nix/design-rules.json. The flake exposes it as
# `lib.codeChecks`, so a repository gets all of them from its flake input:
#
#   checks.x86_64-linux = common.lib.codeChecks { inherit pkgs; src = self; };
{ common }:
{
  pkgs,
  src,
  # The `cargo losos-rules` to run.
  lososRules ? "cargo losos-rules",
  # Clippy's runs: which crates, and which target if not this machine's.
  clippy ? [ "--workspace --all-targets" ],
}:
let
  inherit (pkgs.stdenv.hostPlatform) system;
  usesPackage = lososRules == "cargo losos-rules";
in
pkgs.lib.optionalAttrs (builtins.pathExists "${src}/Cargo.lock") {
  rust = import ./rust.nix {
    inherit
      pkgs
      src
      lososRules
      clippy
      ;
    tools = pkgs.lib.optional usesPackage common.packages.${system}.cargo-losos-rules;
  };
}
// pkgs.lib.optionalAttrs (builtins.pathExists "${src}/nix/design-rules.json") {
  design-rules = import ./design-check.nix { inherit common; } { inherit pkgs src; };
}
// {
  code-rules = import ./code-rules.nix {
    inherit pkgs;
    src = import ./with-code-rules.nix { inherit pkgs src; };
    lososRules = common.packages.${system}.cargo-losos-rules;
  };
  format = pkgs.runCommand "format" { nativeBuildInputs = [ pkgs.nixfmt-tree ]; } ''
    cp -r ${src} tree && chmod -R u+w tree && cd tree
    treefmt --tree-root=. --ci
    touch $out
  '';
}
