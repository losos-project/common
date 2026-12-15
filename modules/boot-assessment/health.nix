# The health gate in userspace: losos-boot-health waits for the units, then
# records the booted generation as known good, or reboots a generation
# that is still being tried.
{
  config,
  lib,
  pkgs,
  ...
}:

let
  cfg = config.losos.common.bootAssessment;
  grub = config.boot.loader.grub;
  programs = import ./programs.nix { inherit pkgs; };
in
lib.mkIf cfg.enable {
  # grub-editenv, to read the state. NixOS puts GRUB on the system only
  # for a BIOS install.
  environment.systemPackages = [ pkgs.grub2 ];

  systemd.services.losos-boot-health = {
    description = "Decide whether this boot is good";
    wantedBy = [ "multi-user.target" ];
    wants = cfg.healthGate.units;
    # Started early, so the timeout also covers a boot that never reaches
    # multi-user.target; it waits for that target itself.
    after = [ "local-fs.target" ];
    # A switch to another generation must not judge the one that booted.
    restartIfChanged = false;
    environment = {
      BOOT_HEALTH_TIMEOUT = toString cfg.healthGate.timeout;
      BOOT_GRUBENV = toString (map (boot: "${boot.path}/grub/grubenv") grub.mirroredBoots);
    };
    serviceConfig = {
      Type = "simple";
      ExecStart = lib.escapeShellArgs ([ (lib.getExe programs.health) ] ++ cfg.healthGate.units);
    };
  };
}
