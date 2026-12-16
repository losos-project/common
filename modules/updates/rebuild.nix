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

    # On the loader in use only, so the other keeps its own default.
    boot.loader.grub.configurationLimit = lib.mkIf config.boot.loader.grub.enable cfg.generations;
    boot.loader.systemd-boot.configurationLimit = lib.mkIf config.boot.loader.systemd-boot.enable cfg.generations;
  };
}
