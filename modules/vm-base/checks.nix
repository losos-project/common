# Eval-only checks of the shared NixOS VM guest base (losos.common.vmBase).
{
  pkgs,
  self,
  nixpkgs,
}:

let
  inherit (nixpkgs) lib;
  inherit (lib) assertMsg;

  evaluate =
    settings: extra:
    (lib.nixosSystem {
      modules = [
        self.nixosModules.vm-base
        extra
        {
          nixpkgs.hostPlatform = pkgs.stdenv.hostPlatform.system;
          losos.common.vmBase = settings;
        }
      ];
    }).config;

  on = evaluate { enable = true; } { };
  efi = evaluate {
    enable = true;
    efi = true;
  } { };
  off = evaluate { enable = false; } {
    boot.loader.grub.enable = false;
    fileSystems."/" = {
      device = "none";
      fsType = "ext4";
    };
    system.stateVersion = "26.11";
  };

  check =
    name: assertions:
    assert lib.all lib.id assertions;
    pkgs.runCommand "vm-base-${name}" { } "touch $out";
in
{
  vm-base-eval = check "eval" [
    (assertMsg on.boot.growPartition "the root partition does not grow on boot")
    (assertMsg on.fileSystems."/".autoResize "the root filesystem does not auto-resize")
    (assertMsg on.services.cloud-init.enable "cloud-init is not enabled")
    (assertMsg (!on.services.cloud-init.network.enable) "cloud-init network should stay disabled")
    (assertMsg on.programs.nix-ld.enable "nix-ld is not enabled for dynamic binaries")
    (assertMsg (!on.boot.tmp.useTmpfs) "/tmp should be disk-backed, not tmpfs")
    (assertMsg on.users.mutableUsers "users must be mutable for cloud-init")
    (assertMsg (
      on.services.logind.settings.Login.HandlePowerKey == "poweroff"
    ) "ACPI poweroff is not configured")
    (assertMsg (
      on.environment.etc."losos-vm-base".text == "losos-project/common\n"
    ) "vm-base marker is missing")
    (assertMsg (
      on.nix.registry.nixpkgs.to.type == "path"
    ) "nixpkgs flake registry is not pinned to a store path")
    (assertMsg efi.boot.loader.systemd-boot.enable "EFI mode does not enable systemd-boot")
    (assertMsg (!off.services.cloud-init.enable) "the module acts while disabled")
    (assertMsg (!(off.environment.etc ? "losos-vm-base")) "vm-base marker is written while disabled")
  ];
}
