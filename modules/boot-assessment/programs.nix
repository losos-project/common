# The two userspace programs of boot assessment. grubenv.sh is shared:
# it reads and writes GRUB's environment block with grub-editenv, whose
# file format is the same for every GRUB platform.
{ pkgs }:

let
  inherit (pkgs) lib;
  program =
    name: file:
    pkgs.writeShellApplication {
      inherit name;
      runtimeInputs = [
        pkgs.grub2
        pkgs.coreutils
        pkgs.gawk
        pkgs.gnused
        pkgs.systemd
      ];
      text = builtins.readFile ./grubenv.sh + builtins.readFile file;
    };
in
{
  arm = program "losos-boot-arm" ./arm.sh;
  health = program "losos-boot-health" ./health.sh;
}
