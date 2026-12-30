# Code shared by LosOS (dasmatus/losos) and LosOS Desktop
# (losos-project/desktop).
#
# Each system takes this flake as an input and imports the modules it wants
# from nixosModules; Rust crates live in one Cargo workspace and are taken
# as git dependencies pinned to a commit. Nothing here assumes either
# system's disk or update model: LosOS rebuilds itself with nixos-rebuild,
# Desktop is an image updated by systemd-sysupdate, and a module that
# differs between them takes an option instead.
#
#   nix flake check   the line gate, formatting and every module's checks
#   nix fmt           format the Nix files
{
  description = "Code shared by LosOS and LosOS Desktop";

  inputs = {
    nixpkgs.url = "https://channels.nixos.org/nixos-unstable/nixexprs.tar.xz";
    # The upstream modules modules/disko and modules/impermanence build on.
    # A system that takes them as inputs of its own sets `follows` on these,
    # so one copy of each module is imported.
    disko.url = "github:nix-community/disko";
    disko.inputs.nixpkgs.follows = "nixpkgs";
    impermanence.url = "github:nix-community/impermanence";
    impermanence.inputs.nixpkgs.follows = "nixpkgs";
    # Only impermanence's own tests use Home Manager.
    impermanence.inputs.home-manager.follows = "";
  };

  outputs =
    {
      self,
      nixpkgs,
      disko,
      impermanence,
    }:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
      ];
      forAllSystems = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});

      # Upstream modules a module of ours imports, by our module's name.
      # Imported by path, so a system that also imports them (through the
      # same `follows`) gets each one once.
      upstream = {
        disko = [ disko.nixosModules.disko ];
        impermanence = [ (import ./nix/impermanence.nix impermanence) ];
      };
    in
    {
      # Every directory under modules/ is one NixOS module, by its name.
      nixosModules =
        nixpkgs.lib.mapAttrs
          (name: _: {
            imports = upstream.${name} or [ ] ++ [ ./modules/${name} ];
          })
          (
            nixpkgs.lib.filterAttrs (_: kind: kind == "directory") (
              if builtins.pathExists ./modules then builtins.readDir ./modules else { }
            )
          );

      # Plain data for builds outside a NixOS configuration: the salmon,
      # its credits and the palette (modules/branding/brand.nix).
      lib.branding = import ./modules/branding/brand.nix;

      # The command and daemon of modules/system-control, for a system that
      # wants them without the module.
      packages = forAllSystems (pkgs: {
        losos-system = pkgs.callPackage ./nix/system.nix { };
        cargo-losos-rules = pkgs.callPackage ./nix/cargo-losos-rules.nix { };
        losos-ghcr-cache = pkgs.callPackage ./nix/ghcr-cache.nix { };
        losos-sign-iso = pkgs.callPackage ./tools/sign-iso { };
        losos-ringtone = import ./modules/branding/ringtone { inherit pkgs; };
        ci-image = pkgs.callPackage ./nix/ci-image.nix { };
        vm-image = import ./nix/vm-image.nix { inherit pkgs nixpkgs self; };
        vm-container-disk = import ./nix/vm-container-disk.nix {
          inherit pkgs;
          vmImage = self.packages.${pkgs.stdenv.hostPlatform.system}.vm-image;
        };
      });

      formatter = forAllSystems (pkgs: pkgs.nixfmt-tree);

      # A module's own checks live beside it in modules/<name>/checks.nix,
      # which returns an attribute set of derivations.
      checks = forAllSystems (
        pkgs:
        let
          moduleChecks = nixpkgs.lib.concatMapAttrs (
            name: _:
            let
              file = ./modules/${name}/checks.nix;
            in
            if builtins.pathExists file then import file { inherit pkgs self nixpkgs; } else { }
          ) self.nixosModules;
        in
        moduleChecks
        // nixpkgs.lib.optionalAttrs (builtins.pathExists ./Cargo.lock) {
          rust = import ./nix/rust.nix { inherit pkgs self; };
        }
        // {
          line-limit = import ./tools/check-lines { inherit pkgs self; };
          code-rules = import ./tools/check-rules { inherit pkgs self; };
          format = pkgs.runCommand "format" { nativeBuildInputs = [ pkgs.nixfmt-tree ]; } ''
            cp -r ${self} tree && chmod -R u+w tree && cd tree
            treefmt --tree-root=. --ci
            touch $out
          '';
        }
      );
    };
}
