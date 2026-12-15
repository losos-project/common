# What makes a start that never reaches userspace still end in a reboot,
# so it spends its try: panic= for a kernel that panics, and a watchdog
# for an initrd that waits forever (for a root or /persist device that
# never comes, or in its emergency mode).
{ config, lib, ... }:

let
  cfg = config.losos.common.bootAssessment;
in
lib.mkIf cfg.enable {
  boot.kernelParams = lib.mkIf (cfg.panicReboot != null) [
    "panic=${toString cfg.panicReboot}"
  ];

  boot.initrd.systemd.services.losos-boot-watchdog = lib.mkIf (cfg.initrdTimeout != null) {
    description = "Reboot an initrd that does not start the system";
    wantedBy = [ "sysinit.target" ];
    # Stopped as the initrd hands over, and kept through an isolate to
    # emergency.target, which is exactly the hang it is for.
    conflicts = [ "initrd-switch-root.target" ];
    before = [ "initrd-switch-root.target" ];
    unitConfig = {
      DefaultDependencies = false;
      IgnoreOnIsolate = true;
    };
    serviceConfig.Type = "simple";
    # Time a passphrase or PIN prompt is open does not count: a person may
    # be typing.
    script = ''
      waited=0
      while [ "$waited" -lt ${toString cfg.initrdTimeout} ]; do
        sleep 5
        set -- /run/systemd/ask-password/ask.*
        if [ ! -e "$1" ]; then
          waited=$((waited + 5))
        fi
      done
      echo "The initrd ran for ${toString cfg.initrdTimeout} seconds without starting the system; rebooting." > /dev/kmsg
      systemctl reboot --force
    '';
  };
}
