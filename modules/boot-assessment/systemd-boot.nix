# systemd-boot counts by itself: it renames an entry's file to spend a try
# before it starts it, so a kernel that panics at once is counted too.
# nixpkgs writes new entries with the counter, and systemd-bless-boot,
# pulled in by its generator whenever the loader reports a counted boot,
# removes it after boot-complete.target.
{ config, lib, ... }:

let
  cfg = config.losos.common.bootAssessment;
in
lib.mkIf (cfg.enable && cfg.loader == "systemd-boot") {
  assertions = [
    {
      assertion = config.boot.loader.systemd-boot.enable;
      message = "losos.common.bootAssessment.loader is systemd-boot, but boot.loader.systemd-boot.enable is off.";
    }
  ];

  boot.loader.systemd-boot.bootCounting = {
    enable = true;
    inherit (cfg) tries;
  };
}
