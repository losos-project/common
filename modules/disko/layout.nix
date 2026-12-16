# losos.common.disko written out as disko.devices: one GPT disk per entry
# in `disks`, the boot partitions and swap on the first,
# and the persistent volume as a partition or an LVM pool.
{ config, lib, ... }:

let
  cfg = config.losos.common.disko;
  persist = cfg.persist;
  first = builtins.head cfg.disks;

  filesystem = {
    type = "filesystem";
    inherit (persist) format extraArgs mountpoint;
    mountOptions = persist.mountOptions;
  };

  # The filesystem, inside LUKS2 when asked for. No `keyFile` in settings:
  # disko would format with it in preference to passwordFile, and a key
  # file that only exists in the initrd does not exist on the installer.
  volume =
    if persist.encryption.enable then
      {
        type = "luks";
        inherit (persist.encryption) name;
        settings = {
          inherit (persist.encryption) allowDiscards;
          # The TPM2 token is a crypttab option; unlock.nix adds the rest.
          crypttabExtraOpts =
            persist.encryption.crypttabExtraOpts
            ++ lib.optional (persist.encryption.unlock == "tpm2") "tpm2-device=auto";
        };
        content = filesystem;
      }
      // lib.optionalAttrs (persist.encryption.passwordFile != null) {
        inherit (persist.encryption) passwordFile;
      }
    else
      filesystem;

  bootPartitions =
    lib.optionalAttrs cfg.biosBoot {
      # GRUB's core image, which has no room between the GPT and the
      # first partition; priority 1 puts it first on the disk.
      boot = {
        type = "EF02";
        size = "1M";
        priority = 1;
      };
    }
    // {
      ESP = {
        type = "EF00";
        inherit (cfg.esp) size;
        content = {
          type = "filesystem";
          format = "vfat";
          inherit (cfg.esp) mountpoint mountOptions;
        };
      };
    }
    // lib.optionalAttrs cfg.swap.enable {
      swap = {
        type = "8200";
        inherit (cfg.swap) size;
        priority = 1200;
      }
      // lib.optionalAttrs (cfg.swap.label != null) { inherit (cfg.swap) label; };
    };

  # The rest of a disk: the persist partition, or a physical volume.
  rest =
    dev:
    if persist.pool == "lvm" then
      {
        pv = {
          size = "100%";
          content = {
            type = "lvm_pv";
            vg = persist.volumeGroup;
          };
        };
      }
    else
      lib.optionalAttrs (dev == first) {
        persist = {
          size = "100%";
          content = volume;
        }
        // lib.optionalAttrs (persist.label != null) { inherit (persist) label; };
      };

  mkDisk =
    index: dev:
    lib.nameValuePair "drive${toString index}" {
      device = dev;
      type = "disk";
      content = {
        type = "gpt";
        partitions = lib.optionalAttrs (dev == first) bootPartitions // rest dev;
      };
    };
in
{
  config = lib.mkIf cfg.enable {
    assertions = [
      {
        assertion = cfg.disks != [ ];
        message = "losos.common.disko.disks must list at least one block device.";
      }
      {
        assertion = persist.encryption.enable -> persist.encryption.passwordFile != null;
        message = "losos.common.disko.persist.encryption needs a passwordFile to format with.";
      }
    ];

    disko.devices = {
      nodev = lib.optionalAttrs cfg.tmpfsRoot.enable {
        "/" = {
          fsType = "tmpfs";
          mountOptions = cfg.tmpfsRoot.options;
        };
      };

      disk = builtins.listToAttrs (lib.imap0 mkDisk cfg.disks);

      lvm_vg = lib.optionalAttrs (persist.pool == "lvm") {
        ${persist.volumeGroup} = {
          type = "lvm_vg";
          lvs.persist = {
            size = "${toString persist.fillPercent}%FREE";
            content = volume;
          };
        };
      };
    };
  };
}
