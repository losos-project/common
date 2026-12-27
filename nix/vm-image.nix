# Bootable QCOW2 VM guest image built from modules/vm-base and this flake's
# pinned nixpkgs. Uses legacy BIOS GRUB on x86_64-linux (matching QEMU SeaBIOS)
# and EFI systemd-boot on aarch64-linux.
{
  pkgs,
  nixpkgs,
  self,
}:

let
  system = pkgs.stdenv.hostPlatform.system;
  isAarch64 = pkgs.stdenv.hostPlatform.isAarch64;
  eval = nixpkgs.lib.nixosSystem {
    modules = [
      self.nixosModules.vm-base
      {
        nixpkgs.hostPlatform = system;
        losos.common.vmBase = {
          enable = true;
          efi = isAarch64;
        };
      }
    ];
  };
in
import "${nixpkgs}/nixos/lib/make-disk-image.nix" {
  inherit pkgs;
  inherit (nixpkgs) lib;
  config = eval.config;
  format = "qcow2";
  partitionTableType = if isAarch64 then "efi" else "legacy";
  diskSize = "auto";
  additionalSpace = "512M";
  installBootLoader = true;
  copyChannel = false;
  label = "nixos";
}
