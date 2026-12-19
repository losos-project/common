# Secure Boot for the installer medium: one signable UEFI loader.
#
# What a UEFI firmware verifies under Secure Boot is the PE binary it is
# asked to start, against the certificates in its `db`, and nothing after
# that unless the started binary verifies the next one itself. The stock
# NixOS ISO starts GRUB, which then reads the kernel and initrd out of the
# ISO9660 filesystem unverified — and GRUB built without shim refuses to
# boot a kernel at all once Secure Boot is on. So the medium does not boot
# through GRUB under UEFI any more. Its `EFI/BOOT/BOOTX64.EFI` is a
# unified kernel image (UKI): systemd-stub with the kernel, the initrd and
# the kernel command line as PE sections, built by `ukify`. The firmware's
# one signature check then covers everything that runs before the squashfs
# is mounted.
#
# The UKI leaves `nix build` UNSIGNED, on purpose. A Nix build is pure and
# its outputs are world-readable store paths that CI pushes to a public
# cache, so the private db key cannot be a build input. `losos-sign-iso`
# signs the finished ISO in place instead: it finds the EFI system
# partition image inside the ISO through the El Torito catalog, pulls the
# UKI out of that FAT image with mtools, `sbsign`s it and writes it back
# over the original. The FAT image is sized with 8 MiB of slack so the
# signed copy, a few KiB larger than the unsigned one, always fits.
#
# The firmware's check stops at the initrd; the system image the medium
# carries (`nix-store.squashfs`) is read by that initrd, unverified by
# anything above it. So the UKI's command line carries the squashfs's
# SHA-256 (`mediumHashParam`), and a stage-1 unit hashes the file on the
# medium before the squashfs is mounted and refuses to go on when they
# differ.
#
# `system.build.isoImage` is forced here because iso-image.nix offers no
# seam for the EFI image: its `efiImg` is a `let` binding, and the only
# way to ship a different one is to turn `isoImage.makeEfiBootable` off
# (so the module adds neither its image nor GRUB's files to the ISO) and
# call make-iso9660-image ourselves with the same arguments plus ours. The
# unsigned UKI is exported as `system.build.uki` for the test and for
# `losos-sign-iso --show`.
{
  config,
  lib,
  pkgs,
  utils,
  modulesPath,
  ...
}:

let
  cfg = config.losos.common.secureBoot;
  built = import ./uki.nix {
    inherit
      config
      lib
      pkgs
      modulesPath
      ;
  };
  inherit (built)
    uki
    efiImg
    squashfs
    mediumHashParam
    ;
  roStoreMount = "${utils.escapeSystemdPath "/sysroot/nix/.ro-store"}.mount";
in
{
  key = "losos-common-secure-boot";
  _file = ./default.nix;
  imports = [ ./options.nix ];

  config = lib.mkIf cfg.enable (
    {
      # Keep iso-image.nix from adding its GRUB image and files; the
      # medium gets the one below instead. BIOS and USB stay as the base
      # profile set them.
      isoImage.makeEfiBootable = lib.mkForce false;

      system.build.uki = lib.mkForce uki;
      system.build.efiImage = efiImg;

      # systemd-stub announces loader features the way systemd-boot does,
      # which turns on the unit that writes a fresh random seed to the ESP
      # at boot. The medium's ESP is a read-only FAT image on a stick, so
      # the unit fails and paints one red line on tty1 for nothing.
      systemd.suppressedSystemUnits = [ "systemd-boot-random-seed.service" ];

      system.build.isoImage = lib.mkForce (
        pkgs.callPackage "${modulesPath}/../lib/make-iso9660-image.nix" (
          {
            inherit (config.isoImage) compressImage volumeID;
            contents = config.isoImage.contents ++ [
              {
                source = efiImg;
                target = "/boot/efi.img";
              }
              {
                source = squashfs;
                target = "/nix-store.squashfs";
              }
            ];
            isoName = "${config.image.baseName}.iso";
            bootable = config.isoImage.makeBiosBootable;
            bootImage = "/isolinux/isolinux.bin";
            syslinux = if config.isoImage.makeBiosBootable then pkgs.syslinux else null;
            # Already built above and added to contents; an empty list
            # here keeps the builder from making a second one.
            squashfsContents = [ ];
            efiBootable = true;
            efiBootImage = "boot/efi.img";
          }
          // lib.optionalAttrs (config.isoImage.makeUsbBootable && config.isoImage.makeBiosBootable) {
            usbBootable = true;
            isohybridMbrImage = "${pkgs.syslinux}/share/syslinux/isohdpfx.bin";
          }
        )
      );

      assertions = [
        {
          assertion = pkgs.stdenv.hostPlatform.isx86_64;
          message = "losos.common.secureBoot: the medium's UKI is built for x86_64 (BOOTX64.EFI) only.";
        }
      ];
    }
    // import ./verify.nix {
      inherit
        lib
        pkgs
        mediumHashParam
        roStoreMount
        ;
    }
  );
}
