# The disk layout's options, under losos.common.disko: the disks, the boot
# partitions on the first one and the tmpfs root. The persistent volume and
# swap are in options-persist.nix.
{ lib, ... }:

let
  inherit (lib) mkOption mkEnableOption types;
in
{
  options.losos.common.disko = {
    enable = mkEnableOption ''
      the disk layout: a tmpfs root, the boot partitions on the first disk
      and one persistent volume, written to `disko.devices`'';

    disks = mkOption {
      type = types.listOf types.str;
      example = [
        "/dev/nvme0n1"
        "/dev/sda"
      ];
      description = ''
        The block devices the layout covers, in order. The first carries the
        boot partitions and swap. Each disk becomes the
        disko disk `drive<index>`, so partition labels read
        `disk-drive0-ESP`. A system installed from one image to whichever
        disk the person picks names a stable path here that the installer
        points at that disk before it runs the disko script.
      '';
    };

    tmpfsRoot = {
      enable = mkOption {
        type = types.bool;
        default = true;
        description = ''
          Whether `/` is a tmpfs, emptied at every boot. disko mounts it
          too, so an install writes into a tmpfs over the new
          `/persist` as the installed system will see it.
        '';
      };
      options = mkOption {
        type = types.listOf types.str;
        default = [ "mode=755" ];
        description = "Mount options of the tmpfs root.";
      };
    };

    biosBoot = mkOption {
      type = types.bool;
      default = false;
      description = ''
        Whether the first disk starts with a 1M BIOS boot partition (type
        EF02, named `boot`), where a loader keeps its BIOS stage: GRUB's
        core image. disko also sets
        `boot.loader.grub.devices` to the first disk when it sees one.
      '';
    };

    esp = {
      size = mkOption {
        type = types.str;
        default = "500M";
        description = ''
          Size of the EFI system partition (named `ESP`) on the first disk.
          It holds every boot entry the system keeps, so it has room for
          several kernels and initrds.
        '';
      };
      mountpoint = mkOption {
        type = types.str;
        default = "/boot";
        description = ''
          Where the ESP is mounted. The boot loader, the kernels and
          initrds of every generation in the menu, and GRUB's environment
          block live there.
        '';
      };
      mountOptions = mkOption {
        type = types.listOf types.str;
        default = [ "umask=0077" ];
        description = "Mount options of the ESP.";
      };
    };

  };
}
