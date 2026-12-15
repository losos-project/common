# Boot assessment in GRUB, under losos.common.bootAssessment.
#
# A new generation gets a number of tries. Before each start of it, GRUB
# spends one in its environment block (grubenv); once none is left, GRUB
# starts the last generation known to be good instead. A generation becomes
# known good when it passes the health gate after it booted. Nothing here
# uses systemd-boot or systemd's boot counting.
#
#   options.nix   losos.common.bootAssessment
#   grub.nix      the counter in grub.cfg, and arming it on each install
#   health.nix    the health gate, which blesses or reboots
#   initrd.nix    panic= and the initrd watchdog
{
  key = "losos-common-boot-assessment";
  _file = ./default.nix;
  imports = [
    ./options.nix
    ./grub.nix
    ./health.nix
    ./initrd.nix
  ];
}
