# Eval-only checks of the layout: an appliance shape (two disks pooled in
# LVM, LUKS2 opened by TPM2, a BIOS boot partition) and a desktop shape (one
# disk, LUKS2 on a plain persist partition opened by a key file, and swap). Each check is a derivation
# that exists only if its assertions held; the disko script is evaluated,
# not run, since formatting needs a VM.
{
  pkgs,
  self,
  nixpkgs,
}:

let
  inherit (nixpkgs) lib;
  inherit (lib) assertMsg;

  evaluate =
    layout:
    (lib.nixosSystem {
      modules = [
        self.nixosModules.disko
        {
          nixpkgs.hostPlatform = pkgs.stdenv.hostPlatform.system;
          # A loader that copies initrd secrets, for the key file path.
          boot.loader.grub.enable = false;
          boot.loader.systemd-boot.enable = true;
          system.stateVersion = "26.11";
          losos.common.disko = layout // {
            enable = true;
          };
        }
      ];
    }).config;

  appliance = evaluate {
    disks = [
      "/dev/vda"
      "/dev/vdb"
    ];
    biosBoot = true;
    persist = {
      pool = "lvm";
      fillPercent = 80;
      extraArgs = [
        "-O"
        "encrypt"
      ];
      encryption = {
        enable = true;
        passwordFile = "/etc/keys/persist-keyfile";
        unlock = "tpm2";
      };
    };
  };

  desktop = evaluate {
    disks = [ "/dev/nvme0n1" ];
    esp.size = "1G";
    persist.encryption = {
      enable = true;
      passwordFile = "/tmp/persist.key";
      unlock = "keyFile";
    };
    swap = {
      enable = true;
      size = "8G";
      label = "losos-swap";
    };
  };

  parts = c: c.disko.devices.disk.drive0.content.partitions;
  failing = c: map (a: a.message) (lib.filter (a: !a.assertion) c.assertions);
  # Forces the generated scripts to evaluate.
  scripts = c: builtins.seq c.system.build.diskoScript.drvPath true;

  check =
    name: assertions:
    assert lib.all lib.id assertions;
    pkgs.runCommand "disko-${name}" { } "touch $out";
in
{
  disko-appliance = check "appliance" [
    (assertMsg (appliance.fileSystems."/".fsType == "tmpfs") "/ is not a tmpfs")
    (assertMsg (
      appliance.fileSystems."/persist".device == "/dev/mapper/persist"
    ) "/persist is not the LUKS mapping")
    (assertMsg (appliance.fileSystems."/boot".fsType == "vfat") "the ESP is not mounted at /boot")
    (assertMsg (
      appliance.boot.initrd.luks.devices.persist.device == "/dev/persist-vg/persist"
    ) "the volume is not opened from the logical volume")
    (assertMsg (
      appliance.boot.initrd.luks.devices.persist.crypttabExtraOpts == [ "tpm2-device=auto" ]
    ) "the TPM2 token is not in crypttab")
    (assertMsg appliance.boot.initrd.systemd.tpm2.enable "the initrd has no TPM2 support")
    (assertMsg (appliance.boot.initrd.secrets == { }) "the TPM2 path puts a key in the initrd")
    (assertMsg appliance.services.lvm.enable "the volume group is not activated")
    (assertMsg (
      appliance.disko.devices.lvm_vg.persist-vg.lvs.persist.size == "80%FREE"
    ) "fillPercent is not the logical volume's size")
    (assertMsg ((parts appliance).boot.type == "EF02") "no BIOS boot partition")
    (assertMsg (
      appliance.disko.devices.disk.drive1.content.partitions ? pv
      && !(appliance.disko.devices.disk.drive1.content.partitions ? ESP)
    ) "the second disk is not a bare physical volume")
    (assertMsg (failing appliance == [ ]) "assertions fail: ${toString (failing appliance)}")
    (scripts appliance)
  ];

  disko-desktop = check "desktop" [
    (assertMsg (
      desktop.boot.initrd.luks.devices.persist.device == "/dev/disk/by-partlabel/disk-drive0-persist"
    ) "the volume is not opened from the persist partition")
    (assertMsg (
      desktop.fileSystems."/persist".device == "/dev/mapper/persist"
    ) "/persist is not the LUKS mapping")
    (assertMsg (
      desktop.boot.initrd.luks.devices.persist.keyFile == "/crypto_keyfile.bin"
      && desktop.boot.initrd.secrets."/crypto_keyfile.bin" == "/tmp/persist.key"
    ) "the key file is not in the initrd")
    (assertMsg (
      desktop.boot.initrd.luks.devices.persist.crypttabExtraOpts == [ ]
    ) "a key file and a TPM2 token are both in crypttab")
    (assertMsg (desktop.fileSystems."/boot".fsType == "vfat") "the ESP is not mounted at /boot")
    (assertMsg ((parts desktop).ESP.size == "1G") "the ESP's size is lost")
    (assertMsg ((parts desktop).swap.label == "losos-swap") "swap's label is lost")
    (assertMsg ((parts desktop).persist.size == "100%") "persist does not take the rest")
    (assertMsg (!((parts desktop) ? boot)) "a BIOS boot partition appeared unasked")
    (assertMsg (!(desktop.disko.devices.lvm_vg ? persist-vg)) "a partition pool made a volume group")
    (assertMsg (failing desktop == [ ]) "assertions fail: ${toString (failing desktop)}")
    (scripts desktop)
  ];
}
