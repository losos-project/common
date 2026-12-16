# The persistent volume's and swap's options, under losos.common.disko.
{ lib, ... }:

let
  inherit (lib) mkOption mkEnableOption types;
in
{
  options.losos.common.disko = {
    persist = {
      pool = mkOption {
        type = types.enum [
          "lvm"
          "partition"
        ];
        default = "partition";
        description = ''
          How the persistent volume is built.

          - `partition`: one partition, named `persist`, taking the rest of
            the first disk. Other disks are left alone.
          - `lvm`: every disk gives the rest of its space to one LVM
            physical volume (partition `pv`), all of them feed the volume
            group {option}`persist.volumeGroup`, and its one logical volume
            `persist` takes {option}`persist.fillPercent` of the free
            extents. A concatenation, not RAID: capacity adds up and any
            one disk failing loses the volume.
        '';
      };

      volumeGroup = mkOption {
        type = types.str;
        default = "persist-vg";
        description = "The volume group's name, with `pool = \"lvm\"`.";
      };

      fillPercent = mkOption {
        type = types.ints.between 1 100;
        default = 100;
        description = ''
          How much of the volume group's free extents the logical volume
          takes, with `pool = "lvm"`. Less than 100 leaves room to grow the
          volume online (lvextend, cryptsetup resize, resize2fs) and for an
          LVM snapshot.
        '';
      };

      encryption = {
        enable = mkEnableOption "LUKS2 under the filesystem";
        name = mkOption {
          type = types.str;
          default = "persist";
          description = "The mapping's name, so the filesystem is `/dev/mapper/<name>`.";
        };
        passwordFile = mkOption {
          type = types.nullOr types.str;
          default = null;
          example = "/etc/keys/persist-keyfile";
          description = ''
            The file disko formats the volume with, on the installer. Read
            through a command substitution, so it must hold no NUL byte and
            no trailing newline. How the volume opens at boot is the
            system's own business: a TPM2 token or a PIN enrolled after the
            format, or a key file in the initrd.
          '';
        };
        crypttabExtraOpts = mkOption {
          type = types.listOf types.str;
          default = [ ];
          example = [ "tpm2-device=auto" ];
          description = "Options added to the volume's line in the initrd's crypttab.";
        };
        allowDiscards = mkOption {
          type = types.bool;
          default = true;
          description = "Whether TRIM reaches the disk through the mapping.";
        };
        unlock = mkOption {
          type = types.enum [
            "tpm2"
            "keyFile"
            "none"
          ];
          default = "none";
          description = ''
            How the initrd opens the volume.

            - `tpm2`: from a TPM2 token enrolled in the LUKS2 header after
              the format (`systemd-cryptenroll`); crypttab gets
              `tpm2-device=auto` and the initrd TPM2 support.
            - `keyFile`: from {option}`passwordFile`, copied into the initrd
              as `/crypto_keyfile.bin`. The initrd lives on the unencrypted
              ESP, so the key is only as safe as the disk.
            - `none`: the system sets the unlock up itself (a Clevis pin, a
              typed passphrase).

            The two are exclusive: systemd-cryptsetup given both a key file
            and `tpm2-device=` reads the file as a sealed TPM2 blob.
          '';
        };
      };

      format = mkOption {
        type = types.str;
        default = "ext4";
        description = ''
          The filesystem. ext4 is the one that implements fscrypt, which
          needs `-O encrypt` at mkfs time ({option}`persist.extraArgs`).
        '';
      };
      extraArgs = mkOption {
        type = types.listOf types.str;
        default = [ ];
        example = [
          "-O"
          "encrypt"
        ];
        description = "Arguments mkfs gets before the device.";
      };
      label = mkOption {
        type = types.nullOr types.str;
        default = null;
        description = ''
          The partition label of the `persist` partition, with
          `pool = "partition"`. Null keeps disko's `disk-drive0-persist`.
        '';
      };
      mountpoint = mkOption {
        type = types.str;
        default = "/persist";
        description = "Where the volume is mounted.";
      };
      mountOptions = mkOption {
        type = types.listOf types.str;
        default = [ "noatime" ];
        description = "Mount options of the volume.";
      };
    };

    swap = {
      enable = mkEnableOption ''
        a swap partition on the first disk, named `swap`. It has no content
        in the layout: the system sets swap up on it, usually through
        crypttab with a new random key every boot, so nothing swapped out
        outlives a power cut'';
      size = mkOption {
        type = types.str;
        example = "8G";
        description = "Size of the swap partition.";
      };
      label = mkOption {
        type = types.nullOr types.str;
        default = null;
        example = "losos-swap";
        description = "The swap partition's label. Null keeps disko's `disk-drive0-swap`.";
      };
    };
  };
}
