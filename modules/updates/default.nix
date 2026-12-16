# Updates from a flake, under losos.common.updates: nixos-rebuild builds
# and activates a new generation on a schedule, the garbage collector
# deletes old ones, and the boot menu keeps a bounded number of them.
#
# The system's configuration is a flake (usually a clone in /etc/nixos)
# plus files that belong to one machine only, such as the drives it was
# installed to. Those files are not in a published tree, so the rebuild
# evaluates impurely and the flake reads them from the machine.
{
  key = "losos-common-updates";
  _file = ./default.nix;
  imports = [
    ./options.nix
    ./rebuild.nix
  ];
}
