# The rules, checks and formatter come from losos-project/common, so
# `nix flake update common` is what brings newer ones.
#
#   nix flake check   every check CI runs
#   nix fmt           format the Nix files
{
  description = "hello";

  inputs = {
    common.url = "git+https://github.com/losos-project/common?shallow=1";
    nixpkgs.follows = "common/nixpkgs";
  };

  outputs =
    {
      self,
      nixpkgs,
      common,
    }:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
      ];
      forAllSystems = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
    in
    {
      # rustfmt, the code rules, clippy, the tests, the line limit and the
      # formatting of the Nix files.
      checks = forAllSystems (
        pkgs:
        common.lib.codeChecks {
          inherit pkgs;
          src = self;
        }
      );

      formatter = common.formatter;

      # What the checks use, for work by hand: `nix develop`.
      devShells = forAllSystems (pkgs: {
        default = pkgs.mkShell {
          packages = [
            common.packages.${pkgs.stdenv.hostPlatform.system}.cargo-losos-rules
            pkgs.bun
            pkgs.cargo
            pkgs.clippy
            pkgs.rustc
            pkgs.rustfmt
          ];
        };
      });
    };
}
