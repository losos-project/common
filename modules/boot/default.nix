# Bootloader and initrd infrastructure, under losos.common.boot.
#
# What a system boots from differs: an appliance may boot from UEFI with
# a TPM2-sealed LUKS volume, a desktop image may use a plain partition or
# a key file. Every system-specific choice is an option, documented on the
# option: legacy BIOS, target drives, TPM2, the latest kernel, LVM and the
# initrd key file.
#
# GRUB is set up on either firmware, systemd stage 1 is enabled with all
# the kernel modules an installed system needs, the removable UEFI
# fallback copy is refreshed on each install, and /persist is marked
# needed for boot.
{
  key = "losos-common-boot";
  _file = ./default.nix;
  imports = [
    ./options.nix
    ./bootloader.nix
    ./initrd.nix
  ];
}
