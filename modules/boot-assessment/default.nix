# Boot assessment for LosOS and LosOS Desktop: a new boot entry has a few
# tries, each start spends one before userspace runs, and only a boot that
# passes the health gate and reaches boot-complete.target marks it good.
# An entry that runs out of tries goes behind the older one, so the machine
# falls back by itself, with no one at a shell.
#
#   options.nix       losos.common.bootAssessment
#   health.nix        the gate in front of boot-complete.target
#   initrd.nix        the watchdog for a hung initrd, and panic=
#   systemd-boot.nix  the loader counts; systemd-bless-boot blesses
#   limine.nix        the initrd counts; losos-boot-bless blesses
{
  imports = [
    ./options.nix
    ./health.nix
    ./initrd.nix
    ./systemd-boot.nix
    ./limine.nix
  ];
}
