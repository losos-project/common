# The health gate: boot-complete.target, which both blesses wait for, is
# reached only once the units named are active, within the timeout.
{
  config,
  lib,
  pkgs,
  ...
}:

let
  cfg = config.losos.common.bootAssessment;
  gate = cfg.healthGate;
  programs = import ./programs.nix { inherit pkgs; };
in
lib.mkIf cfg.enable {
  systemd.services.losos-boot-health = lib.mkIf (gate.units != [ ]) {
    description = "Wait until the units a good boot needs are active";
    requiredBy = [ "boot-complete.target" ];
    before = [ "boot-complete.target" ];
    wants = gate.units;
    environment = {
      BOOT_HEALTH_TIMEOUT = toString gate.timeout;
      BOOT_HEALTH_REBOOT = if gate.rebootOnFailure then "1" else "0";
    };
    serviceConfig = {
      Type = "oneshot";
      RemainAfterExit = true;
      ExecStart = lib.escapeShellArgs ([ (lib.getExe programs.health) ] ++ gate.units);
      TimeoutStartSec = gate.timeout + 60;
    };
  };

  # Upstream's unit is RequiredBy= the target, and NixOS ignores [Install]
  # sections, so that is said here too.
  systemd.additionalUpstreamSystemUnits = lib.mkIf gate.noFailedUnits [
    "systemd-boot-check-no-failures.service"
  ];
  systemd.services.systemd-boot-check-no-failures = lib.mkIf gate.noFailedUnits {
    requiredBy = [ "boot-complete.target" ];
  };
}
