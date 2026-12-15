# What makes a start that never reaches the system still end in a reboot,
# so the next start spends the next try: panic= for a kernel that panics,
# and a watchdog for an initrd that waits forever (for a /usr or root
# device that never comes, or in its emergency mode).
{
  config,
  lib,
  pkgs,
  ...
}:

let
  cfg = config.losos.common.bootAssessment;
  programs = import ./programs.nix { inherit pkgs; };
in
lib.mkIf cfg.enable {
  boot.kernelParams = lib.mkIf (cfg.panicReboot != null) [
    "panic=${toString cfg.panicReboot}"
  ];

  boot.initrd.systemd.storePaths = lib.mkIf (cfg.initrdTimeout != null) [ programs.watchdog ];

  boot.initrd.systemd.services.losos-boot-watchdog = lib.mkIf (cfg.initrdTimeout != null) {
    description = "Reboot an initrd that does not start the system";
    wantedBy = [ "sysinit.target" ];
    # Stopped as the initrd hands over, and kept through an isolate to
    # emergency.target, which is exactly the hang it is for.
    conflicts = [ "initrd-switch-root.target" ];
    before = [ "initrd-switch-root.target" ];
    environment.BOOT_INITRD_TIMEOUT = toString cfg.initrdTimeout;
    unitConfig = {
      DefaultDependencies = false;
      IgnoreOnIsolate = true;
    };
    serviceConfig = {
      Type = "simple";
      ExecStart = lib.getExe programs.watchdog;
    };
  };
}
