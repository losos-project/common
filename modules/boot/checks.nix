# Eval-only checks of the boot module: UEFI with TPM2 sets the removable
# fallback, TPM2 initrd support and the latest kernel; BIOS with a key
# file writes GRUB to the first drive and puts the key in the initrd;
# disabled adds nothing; latestKernel false leaves the default kernel.
{
  pkgs,
  self,
  nixpkgs,
}:

let
  inherit (nixpkgs) lib;
  inherit (lib) assertMsg elem hasInfix;

  evaluate =
    extra: settings:
    (lib.nixosSystem {
      modules = [
        self.nixosModules.boot
        extra
        {
          nixpkgs.hostPlatform = pkgs.stdenv.hostPlatform.system;
          # GRUB and LVM default on in nixpkgs; start off so the module's
          # own enable is what the check sees.
          boot.loader.grub.enable = lib.mkDefault false;
          services.lvm.enable = lib.mkDefault false;
          fileSystems."/" = {
            device = "none";
            fsType = "tmpfs";
          };
          system.stateVersion = "26.11";
          losos.common.boot = {
            enable = true;
          }
          // settings;
        }
      ];
    }).config;

  persist = {
    fileSystems."/persist" = {
      device = "none";
      fsType = "tmpfs";
    };
  };

  uefi = evaluate persist { persistMount = "/persist"; };
  bios = evaluate persist {
    persistMount = "/persist";
    bios = true;
    targetDrives = [ "/dev/sda" ];
    tpm = false;
  };
  off = evaluate persist {
    persistMount = "/persist";
    enable = lib.mkForce false;
  };
  lts = evaluate persist {
    persistMount = "/persist";
    latestKernel = false;
  };
  noPersist = evaluate { } { };
  unmarked = evaluate persist { };

  kernel = c: c.boot.kernelPackages.kernel.version;
  modules = c: c.boot.initrd.availableKernelModules;

  check =
    name: assertions:
    assert lib.all lib.id assertions;
    pkgs.runCommand "boot-${name}" { } "touch $out";
in
{
  boot-eval = check "eval" [
    (assertMsg uefi.boot.loader.grub.enable "UEFI has no GRUB")
    (assertMsg uefi.boot.loader.grub.efiSupport "UEFI GRUB has no EFI support")
    (assertMsg uefi.boot.loader.efi.canTouchEfiVariables "UEFI cannot touch EFI variables")
    (assertMsg (uefi.boot.loader.grub.devices == [ "nodev" ]) "UEFI GRUB is not installed to nodev")
    (assertMsg (hasInfix "EFI/BOOT/BOOTX64.EFI" uefi.boot.loader.grub.extraInstallCommands) "UEFI has no removable fallback copy")
    (assertMsg uefi.boot.initrd.systemd.tpm2.enable "TPM2 is off by default")
    (assertMsg (elem "tpm_tis" (modules uefi)) "tpm_tis is not in the initrd")
    (assertMsg (elem "dm_mod" (modules uefi)) "dm_mod is not in the initrd")
    (assertMsg (elem "vmw_pvscsi" (modules uefi)) "the VMware driver is not in the initrd")
    (assertMsg uefi.services.lvm.enable "LVM is off by default")
    (assertMsg (uefi.boot.initrd.secrets == { }) "the TPM2 path puts a key in the initrd")
    (assertMsg uefi.fileSystems."/persist".neededForBoot "/persist is not needed for boot")
    (assertMsg (
      !(noPersist.fileSystems ? "/persist")
    ) "a system without /persist gets a partial filesystem entry")
    (assertMsg (
      !unmarked.fileSystems."/persist".neededForBoot
    ) "persistMount = null still marks the filesystem for boot")
    (assertMsg (
      kernel uefi == pkgs.linuxPackages_latest.kernel.version
    ) "the latest kernel is not the default")

    (assertMsg (!bios.boot.loader.grub.efiSupport) "BIOS GRUB still has EFI support")
    (assertMsg (!bios.boot.loader.efi.canTouchEfiVariables) "BIOS GRUB touches EFI variables")
    (assertMsg (
      bios.boot.loader.grub.devices == [ "/dev/sda" ]
    ) "BIOS GRUB is not on the first target drive")
    (assertMsg (
      !hasInfix "BOOTX64.EFI" bios.boot.loader.grub.extraInstallCommands
    ) "BIOS gets the UEFI fallback copy")
    (assertMsg (!bios.boot.initrd.systemd.tpm2.enable) "TPM2 is on for a key file box")
    (assertMsg (!(elem "tpm_tis" (modules bios))) "tpm_tis is in a non-TPM initrd")
    (assertMsg (
      bios.boot.initrd.secrets."/crypto_keyfile.bin" == "/etc/keys/persist-keyfile"
    ) "the key file is not in the initrd")
    (assertMsg (
      bios.boot.initrd.luks.devices.persist.keyFile == "/crypto_keyfile.bin"
    ) "the volume does not use the initrd key file")

    (assertMsg (!off.boot.loader.grub.enable) "a disabled boot module enables GRUB")
    (assertMsg (!off.services.lvm.enable) "a disabled boot module enables LVM")
    (assertMsg (!(elem "tpm_tis" (modules off))) "a disabled boot module adds the TPM module")

    (assertMsg (
      kernel lts != pkgs.linuxPackages_latest.kernel.version
    ) "latestKernel = false still uses the latest kernel")
    (assertMsg (
      kernel lts == pkgs.linuxPackages.kernel.version
    ) "latestKernel = false does not keep the default kernel")
  ];
}
