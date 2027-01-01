# The design rules over a repository: how its interface is drawn, and what its
# code may not take for granted (`cargo losos-rules --design`). The flake
# exposes it as `lib.designCheck`, for a repository that holds these rules and
# not the code rules of `lib.codeChecks`:
#
#   design-rules = common.lib.designCheck { inherit pkgs; src = self; };
{ common }:
{ pkgs, src }:
pkgs.runCommand "design-rules"
  {
    nativeBuildInputs = [
      common.packages.${pkgs.stdenv.hostPlatform.system}.cargo-losos-rules
      pkgs.cargo
    ];
  }
  ''
    export CARGO_HOME=$TMPDIR/cargo
    cd ${src}
    cargo losos-rules --design
    touch $out
  ''
