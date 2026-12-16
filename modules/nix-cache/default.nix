# A local copy of the binary caches, under losos.common.nixCache.
#
# /nix keeps a path only while a generation refers to it. The garbage
# collector deletes the compilers and other build-time inputs an update
# fetched to build the machine's own derivations, and the next update
# fetches them again, from the internet, every time. With this on, every
# Nix download goes through `losos-nix-cache`, an nginx of its own on
# loopback that asks peers on the LAN and then the upstream caches in
# order and keeps each answer on disk, held to a size cap and a free-space
# floor, least recently used first.
#
# Trust does not move. nginx stores and returns upstream bytes unchanged,
# and Nix checks every narinfo's signature against its trusted keys just
# as when it asked cache.nixos.org itself.
{
  key = "losos-common-nix-cache";
  _file = ./default.nix;
  imports = [
    ./options.nix
    ./service.nix
  ];
}
