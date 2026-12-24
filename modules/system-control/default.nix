# System administration without root: see options.nix. The daemon runs as
# losos-system and acts through systemd, after asking polkit about whoever
# called it. The distribution's polkit rules are what let that account
# manage units, so the rules below are most of what the module is.
{
  config,
  lib,
  ...
}:

let
  cfg = config.losos.common.systemControl;
  account = "losos-system";
  quoted = list: lib.concatMapStringsSep ", " builtins.toJSON list;
in
{
  key = "losos-common-system-control";
  _file = ./default.nix;
  imports = [ ./options.nix ];

  config = lib.mkIf cfg.enable {
    environment.systemPackages = [ cfg.package ];

    # A system user with no shell and no password: nobody logs in as it,
    # only the daemon runs as it.
    users.users.${account} = {
      isSystemUser = true;
      group = account;
      description = "the system service";
      home = "/var/lib/${account}";
    };
    users.groups.${account} = { };

    # The D-Bus policy, the activation file, and the polkit actions, which
    # name the account as their owner.
    services.dbus.packages = [ cfg.package ];
    environment.pathsToLink = [ "/share/polkit-1/actions" ];
    security.polkit.enable = true;

    # Started by the bus on the first call, and gone after a minute idle.
    systemd.services.losos-system = {
      description = "System administration without root";
      serviceConfig = {
        Type = "dbus";
        BusName = "org.losos1.System";
        ExecStart = lib.escapeShellArgs [
          "${cfg.package}/bin/losos-systemd"
          "--install"
          cfg.update.install
          "--reboot"
          cfg.update.reboot
        ];
        User = account;
        Group = account;
        StateDirectory = account;
        # Everything it does, it does over the system bus: it needs no
        # capability, no network, no devices and nothing of the file system.
        CapabilityBoundingSet = "";
        PrivateDevices = true;
        NoNewPrivileges = true;
        ProtectSystem = "strict";
        ProtectHome = true;
        PrivateTmp = true;
        PrivateNetwork = true;
        ProtectKernelTunables = true;
        ProtectKernelModules = true;
        ProtectKernelLogs = true;
        ProtectControlGroups = true;
        ProtectClock = true;
        ProtectHostname = true;
        RestrictAddressFamilies = [ "AF_UNIX" ];
        RestrictNamespaces = true;
        RestrictRealtime = true;
        RestrictSUIDSGID = true;
        LockPersonality = true;
        MemoryDenyWriteExecute = true;
        SystemCallArchitectures = "native";
        SystemCallFilter = [ "@system-service" ];
        UMask = "0077";
      };
    };

    security.polkit.extraConfig = lib.mkMerge [
      ''
        // The service manages units without asking anyone: it has already
        // asked polkit about its caller (org.losos1.system.*) before it
        // does. Not the units that would make that a way to root, and it
        // does not take away the ones that have to stay up.
        polkit.addRule(function (action, subject) {
          var neverStart = [${quoted cfg.neverStart}];
          var neverStop = [${quoted cfg.neverStop}];
          var unit = action.lookup("unit");
          var stops = ["stop", "restart"].indexOf(action.lookup("verb")) >= 0;
          if (
            action.id === "org.freedesktop.systemd1.manage-units" &&
            subject.user === "${account}" &&
            neverStart.indexOf(unit) < 0 &&
            !(stops && neverStop.indexOf(unit) >= 0)
          ) {
            return polkit.Result.YES;
          }
          return polkit.Result.NOT_HANDLED;
        });
      ''
      # Last, so a narrower rule before it still answers first.
      (lib.mkIf cfg.exclusive (
        lib.mkAfter ''
          polkit.addRule(function (action, subject) {
            var systemd = [
              "org.freedesktop.systemd1.manage-units",
              "org.freedesktop.systemd1.manage-unit-files",
              "org.freedesktop.systemd1.reload-daemon",
              "org.freedesktop.systemd1.set-environment",
            ];
            if (systemd.indexOf(action.id) >= 0 && subject.user !== "${account}") {
              return polkit.Result.NO;
            }
            return polkit.Result.NOT_HANDLED;
          });
        ''
      ))
    ];
  };
}
