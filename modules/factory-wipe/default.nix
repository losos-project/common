# The boot-time wipe of a factory reset, under losos.common.factoryWipe.
#
# The system leaves a marker on its persistent volume and restarts. Early
# in the next boot, before sysinit.target and before any service that owns
# the data has started, this deletes what the owner's use left there, then
# overwrites the free space, and removes the marker last, so an interrupted
# wipe runs again.
#
# A KEEP-LIST, NOT A DELETE-LIST. impermanence persists all of /var, and a
# list of what to delete misses whatever a module adds later. So every
# entry under the swept directory goes except `keep` and the directories
# that lead to a kept path. What to empty without removing, what else to
# remove and which git histories start again are options too.
{
  key = "losos-common-factory-wipe";
  _file = ./default.nix;
  imports = [
    ./options.nix
    ./service.nix
  ];
}
