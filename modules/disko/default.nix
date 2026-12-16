# The disk layout, under losos.common.disko, written as disko.devices.
#
# Building blocks both systems use: a tmpfs root, an EFI system partition
# (and a BIOS boot partition where a legacy BIOS loader needs one), a
# persistent volume that is one partition or an LVM pool over every disk,
# optionally LUKS2 opened by a TPM2 token or a key file in the initrd, and
# optional swap. disko formats and mounts it from the installer; with
# `disko.enableConfig` the installed system gets its fileSystems and
# crypttab from the same declaration.
#
# The flake output imports disko's own module beside this one.
{
  key = "losos-common-disko";
  _file = ./default.nix;
  imports = [
    ./options.nix
    ./options-persist.nix
    ./layout.nix
    ./unlock.nix
  ];
}
