# Eval-only checks of the layout: an appliance shape (two disks pooled in
# LVM, LUKS2, a BIOS boot partition) and a desktop shape (one disk, LUKS2
# on a plain persist partition, and swap). Each check is a derivation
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
          boot.loader.grub.enable = false;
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
        crypttabExtraOpts = [ "tpm2-device=auto" ];
      };
    };
  };

  desktop = evaluate {
    disks = [ "/dev/nvme0n1" ];
    esp.size = "1G";
    persist.encryption = {
      enable = true;
      passwordFile = "/tmp/persist.key";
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
    (assertMsg (lib.elem "tpm2-device=auto" appliance.boot.initrd.luks.devices.persist.crypttabExtraOpts) "crypttab options are lost")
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
