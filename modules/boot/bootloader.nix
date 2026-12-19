# GRUB on either firmware and the removable UEFI fallback copy.
{ config, lib, pkgs, ... }:

let
  cfg = config.losos.common.boot;
in
{
  config = lib.mkIf cfg.enable {
    # UEFI: GRUB in the ESP, with a firmware boot entry and a copy at the
    # removable path (below). Legacy BIOS: GRUB written to the first target
    # drive, whose BIOS boot partition the layout creates. /boot is the same
    # vfat partition either way, which is also where GRUB keeps the
    # environment block that boot assessment counts tries in.
    boot.loader.grub = {
      enable = true;
      efiSupport = !cfg.bios;
      devices = lib.mkDefault (
        if cfg.bios then [ (builtins.head cfg.targetDrives) ] else [ "nodev" ]
      );
      # Firmware that forgets its boot entries (a cleared CMOS, a board that
      # keeps only the removable path) still finds GRUB at
      # EFI/BOOT/BOOTX64.EFI. grub-install writes its image only when GRUB
      # itself changes, so the copy is refreshed on every install.
      extraInstallCommands = lib.mkIf (!cfg.bios) ''
        grub_efi=${config.boot.loader.efi.efiSysMountPoint}/EFI/${config.system.nixos.distroName}-boot/grubx64.efi
        removable=${config.boot.loader.efi.efiSysMountPoint}/EFI/BOOT/BOOTX64.EFI
        if [ -e "$grub_efi" ] && ! ${pkgs.diffutils}/bin/cmp -s "$grub_efi" "$removable"; then
          ${pkgs.coreutils}/bin/mkdir -p "''${removable%/*}"
          ${pkgs.coreutils}/bin/cp "$grub_efi" "$removable.tmp"
          ${pkgs.coreutils}/bin/mv "$removable.tmp" "$removable"
        fi
      '';
    };
    boot.loader.efi.canTouchEfiVariables = !cfg.bios;
  };
}
