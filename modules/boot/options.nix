# The options of bootloader and initrd setup, under losos.common.boot.
{ lib, ... }:

let
  inherit (lib) mkOption mkEnableOption types;
in
{
  options.losos.common.boot = {
    enable = mkEnableOption ''
      the bootloader and systemd stage-1 initrd infrastructure: GRUB on
      UEFI or BIOS, an initrd with the drivers and optional TPM2 support,
      LVM activation, the latest kernel and an optional initrd key file'';

    bios = mkOption {
      type = types.bool;
      default = false;
      description = ''
        Whether GRUB boots from legacy BIOS instead of UEFI. On BIOS the
        first drive of {option}`targetDrives` gets the BIOS boot partition
        and GRUB is written to it; on UEFI GRUB goes in the ESP and a copy
        is kept at the removable path.
      '';
    };

    targetDrives = mkOption {
      type = types.listOf types.str;
      default = [ ];
      example = [ "/dev/sda" ];
      description = ''
        The drives the layout uses, in order. Only the first is used here,
        as GRUB's device when {option}`bios` is true; with UEFI it is
        unused.
      '';
    };

    tpm = mkOption {
      type = types.bool;
      default = true;
      description = ''
        Whether the initrd carries TPM2 support and the tpm_tis driver, so
        a LUKS2 token can be unsealed from the chip at boot. When false,
        {option}`keyfile` can put a key file into the initrd instead.
      '';
    };

    latestKernel = mkOption {
      type = types.bool;
      default = true;
      description = ''
        Whether to track the latest upstream kernel
        (`pkgs.linuxPackages_latest`) as a default, leaving a system free
        to override `boot.kernelPackages`. A system with its own kernel
        policy sets this false to keep the nixpkgs default.
      '';
    };

    lvm = mkOption {
      type = types.bool;
      default = true;
      description = ''
        Whether to enable LVM. With the systemd initrd this also puts lvm2
        in the initrd so the volume group is active before cryptsetup
        opens a volume on it. A system whose persistent volume is a plain
        partition can turn it off.
      '';
    };

    keyfile = mkOption {
      type = types.nullOr types.str;
      default = "/etc/keys/persist-keyfile";
      description = ''
        The LUKS key file copied into the initrd as `/crypto_keyfile.bin`
        when {option}`tpm` is false, and the keyFile the persistent
        volume's crypttab entry points at. It must exist when the initrd
        is built. On a TPM2 system no secret is declared, since the
        recovery key file inside /persist would otherwise be baked onto
        the unencrypted ESP. `null` declares none and leaves the initrd's
        crypttab to the layout.
      '';
    };

    persistMount = mkOption {
      type = types.nullOr types.str;
      default = null;
      example = "/persist";
      description = ''
        Where the persistent volume is mounted. A system with one sets its
        mountpoint here, and it is marked `neededForBoot` because
        impermanence's bind mounts are made from the initrd. `null`, the
        default, marks nothing: a system without a persistent volume
        (such as the desktop image) gets no partial `fileSystems` entry.
      '';
    };
  };
}
