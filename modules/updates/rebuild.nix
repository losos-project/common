# losos.common.updates written out as system.autoUpgrade, nix.gc and the
# boot loaders' generation caps.
{ config, lib, ... }:

let
  cfg = config.losos.common.updates;
in
{
  config = lib.mkIf cfg.enable {
    system.autoUpgrade = {
      enable = true;
      inherit (cfg)
        flake
        dates
        randomizedDelaySec
        allowReboot
        ;
      flags = lib.optional cfg.impure "--impure";
    };

    nix.gc = lib.mkIf cfg.gc.enable {
      automatic = true;
      inherit (cfg.gc) dates;
      options = "--delete-older-than ${cfg.gc.olderThan}";
    };

    boot.loader.grub.configurationLimit = cfg.generations;
    boot.loader.systemd-boot.configurationLimit = cfg.generations;
  };
}
