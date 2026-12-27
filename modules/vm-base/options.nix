# Options for the shared LosOS NixOS VM guest base (losos.common.vmBase).
{
  lib,
  pkgs,
  ...
}:

{
  options.losos.common.vmBase = {
    enable = lib.mkEnableOption "the lean LosOS NixOS VM guest base";

    hostName = lib.mkOption {
      type = lib.types.str;
      default = "losos-vm";
      description = "Default host name before cloud-init sets one.";
    };

    stateVersion = lib.mkOption {
      type = lib.types.str;
      default = "26.11";
      description = "NixOS system.stateVersion for the VM guest image.";
    };

    efi = lib.mkOption {
      type = lib.types.bool;
      default = pkgs.stdenv.hostPlatform.isAarch64;
      description = "Boot with UEFI systemd-boot instead of BIOS GRUB.";
    };

    firewall = lib.mkOption {
      type = lib.types.bool;
      default = false;
      description = "Enable the guest firewall; off by default because the host VM runner isolates the guest.";
    };

    nixRegistry = lib.mkOption {
      type = lib.types.bool;
      default = true;
      description = "Pin the nixpkgs flake registry to this flake's nixpkgs store path.";
    };

    extraPackages = lib.mkOption {
      type = lib.types.listOf lib.types.package;
      default = [ ];
      description = "Additional packages installed in the VM guest image.";
    };
  };
}
