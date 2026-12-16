# Log limits, under losos.common.logCaps.
#
# A machine nobody logs in to does not notice its logs filling the disk,
# and on a system whose /var shares a volume with /nix a log that grows
# without end ends as an update with no room to build. Each log here is
# capped: the journal by size and age, the kubelet's per-container logs,
# a size bound on nixpkgs' weekly nginx rule, the system's own append-only
# files by logrotate, and Nix's per-derivation build logs by age, which
# the garbage collector leaves behind.
{
  key = "losos-common-log-caps";
  _file = ./default.nix;
  imports = [
    ./options.nix
    ./caps.nix
  ];
}
