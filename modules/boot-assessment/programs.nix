# The four programs of boot assessment. They name no store paths for their
# tools: the initrd's own /bin has what the counter and the watchdog need
# (bash, coreutils, mount, udevadm, systemctl), and the initrd takes no
# closure beyond a program's own binaries, so they use nothing else. The
# system's PATH has what the bless and the health gate use.
{ pkgs }:

let
  inherit (pkgs) lib;
  program =
    name: files:
    pkgs.writeShellApplication {
      inherit name;
      text = lib.concatMapStrings builtins.readFile ([ ./tries.sh ] ++ files);
      # tries.sh is shared, and not every program reads all it defines.
      excludeShellChecks = [
        "SC2034"
        "SC2329"
      ];
    };
in
{
  count = program "losos-boot-count" [
    ./menu.sh
    ./count.sh
  ];
  bless = program "losos-boot-bless" [ ./bless.sh ];
  health = program "losos-boot-health" [ ./health.sh ];
  watchdog = program "losos-boot-watchdog" [ ./watchdog.sh ];
}
