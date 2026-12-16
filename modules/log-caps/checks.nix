# Eval-only checks of log limits: the journal is capped, both kubelets get
# the pod log rotation without losing a setting of their own, nginx's rule
# keeps nixpkgs' schedule with the size bound added, a file rule rotates
# by rename or by copy, and the build log age can be left out.
{
  pkgs,
  self,
  nixpkgs,
}:

let
  inherit (nixpkgs) lib;
  inherit (lib) assertMsg;

  evaluate =
    settings: extra:
    (lib.nixosSystem {
      modules = [
        self.nixosModules.log-caps
        extra
        {
          nixpkgs.hostPlatform = pkgs.stdenv.hostPlatform.system;
          boot.loader.grub.enable = false;
          fileSystems."/".device = "none";
          system.stateVersion = "26.11";
          losos.common.logCaps = {
            enable = true;
          }
          // settings;
        }
      ];
    }).config;

  server =
    evaluate
      {
        files = {
          audit.path = "/var/lib/example/audit.log";
          rebuild = {
            path = "/var/lib/example/rebuild.log";
            copytruncate = true;
          };
        };
      }
      {
        services.nginx.enable = true;
        services.rke2.extraKubeletConfig.port = 10260;
      };
  image = evaluate {
    nixBuildLogAge = null;
    journal.maxUse = "1G";
    podLogs.enable = false;
  } { };
  off = evaluate { enable = lib.mkForce false; } { services.nginx.enable = true; };
  badSize =
    builtins.tryEval
      (evaluate { journal.maxUse = "lots"; } { }).services.journald.settings.Journal.SystemMaxUse;

  journal = c: c.services.journald.settings.Journal;
  rotate = c: c.services.logrotate.settings;
  tmpfiles = c: c.systemd.tmpfiles.rules;
  drvs = "e /nix/var/log/nix/drvs - - - 30d";

  check =
    name: assertions:
    assert lib.all lib.id assertions;
    pkgs.runCommand "log-caps-${name}" { } "touch $out";
in
{
  log-caps-eval = check "eval" [
    (assertMsg ((journal server).SystemMaxUse == "512M") "the journal is not capped")
    (assertMsg ((journal server).MaxRetentionSec == "1month") "the journal keeps entries for ever")
    (assertMsg (
      server.services.k3s.extraKubeletConfig.containerLogMaxFiles == 3
    ) "k3s's pod logs are not capped")
    (assertMsg (
      server.services.rke2.extraKubeletConfig.containerLogMaxSize == "10Mi"
    ) "rke2's pod logs are not capped")
    (assertMsg (
      server.services.rke2.extraKubeletConfig.port == 10260
    ) "merging the cap dropped the kubelet's own setting")
    (assertMsg ((rotate server).nginx.maxsize == "20M") "nginx's rule has no size bound")
    (assertMsg ((rotate server).nginx.frequency == "weekly") "nginx's own schedule was replaced")
    (assertMsg ((rotate server).audit.delaycompress) "a renamed file is compressed while still written")
    (assertMsg (!(rotate server).audit.copytruncate) "a file opened per line is copied")
    (assertMsg ((rotate server).rebuild.copytruncate) "a file held open is renamed under its writer")
    (assertMsg (!(rotate server).rebuild.delaycompress) "copytruncate delays compression")
    (assertMsg (lib.elem drvs (tmpfiles server)) "Nix's build logs are kept for ever")
    (assertMsg ((journal image).SystemMaxUse == "1G") "the journal size is not passed on")
    (assertMsg (!(lib.elem drvs (tmpfiles image))) "a null age still cleans Nix's build logs")
    (assertMsg (image.services.k3s.extraKubeletConfig == { }) "pod logs off still sets the kubelet")
    (assertMsg (!((rotate off).nginx ? maxsize)) "the module acts while off")
    (assertMsg (!(journal off ? SystemMaxUse)) "the journal is capped while off")
    (assertMsg (!badSize.success) "a journal size with no unit is accepted")
  ];
}
