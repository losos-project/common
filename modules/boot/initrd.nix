# systemd stage-1 initrd, its kernel modules, TPM2 and LVM wiring, the
# optional latest kernel and the non-TPM key file secret.
{
  config,
  lib,
  pkgs,
  ...
}:

let
  cfg = config.losos.common.boot;
  keyfile = !cfg.tpm && cfg.keyfile != null;
in
{
  config = lib.mkIf cfg.enable {
    # Latest upstream kernel as a default, so a system can still pin its
    # own. A system that tracks an LTS sets latestKernel false.
    boot.kernelPackages = lib.mkIf cfg.latestKernel (lib.mkDefault pkgs.linuxPackages_latest);

    # The systemd stage 1 initrd is the only initrd left; TPM2 support is
    # a prerequisite for TPM2-based LUKS unlock.
    boot.initrd.systemd.tpm2.enable = cfg.tpm;

    # With systemd stage 1 the VG must be activated before cryptsetup
    # looks for a volume on it. This enables lvm2 at runtime and in the
    # initrd, which activates volume groups early.
    services.lvm.enable = lib.mkIf cfg.lvm true;

    # dm_mod is the device-mapper base (LVM and LUKS both sit on it);
    # dm-snapshot is pulled in by layouts that use snapshots. tpm_tis
    # must be in the initrd for the TPM2 token to be readable early.
    #
    # The virtio entries let an installed system boot inside QEMU, and the
    # VMware SCSI drivers cover every controller Workstation offers for a
    # virtual disk (lsilogic, lsilogicsas and PVSCSI). Real hardware never
    # loads these.
    boot.initrd.availableKernelModules = lib.optional cfg.tpm "tpm_tis" ++ [
      "dm_mod"
      "dm-snapshot"
      "xhci_pci"
      "ahci"
      "nvme"
      "usb_storage"
      "sd_mod"
      "virtio_pci"
      "virtio_blk"
      "virtio_scsi"
      "mptspi"
      "mpt3sas"
      "vmw_pvscsi"
    ];

    # On the key file path, inject the key file from the host into the
    # initrd and point the persistent volume's crypttab entry at it. Not
    # disko's settings.keyFile: disko formats with that and the initrd's
    # copy only exists inside the initrd. On the TPM path declare no
    # secret: the recovery key file exists inside /persist too, and an
    # entry here would bake it onto the unencrypted ESP.
    boot.initrd.secrets = lib.mkIf keyfile {
      "/crypto_keyfile.bin" = cfg.keyfile;
    };
    boot.initrd.luks.devices = lib.mkIf keyfile {
      persist.keyFile = "/crypto_keyfile.bin";
    };

    # Impermanence bind-mounts from the persistent volume, so it must be
    # mounted before the sysroot is populated. Only a system that sets
    # persistMount has one: touching fileSystems unconditionally would
    # create a partial entry that fails evaluation on its missing fsType.
    fileSystems = lib.mkIf (cfg.persistMount != null) {
      ${cfg.persistMount}.neededForBoot = true;
    };
  };
}
