# What losos.common.logCaps sets: journald's limits, the kubelet's pod log
# rotation in both Kubernetes distributions, logrotate rules, and a
# tmpfiles age for Nix's build logs.
{ config, lib, ... }:

let
  cfg = config.losos.common.logCaps;

  # Per container, so a chatty pod cannot take more than this whatever it
  # prints. A non-empty extraKubeletConfig makes nixpkgs pass a
  # KubeletConfiguration file, which k3s and rke2 lay over their own
  # defaults; neither sets these two. Harmless where a cluster is off.
  podLogs = {
    containerLogMaxSize = cfg.podLogs.maxSize;
    containerLogMaxFiles = cfg.podLogs.maxFiles;
  };

  # A file opened per line and created again when missing is renamed;
  # one held open in append mode is copied and truncated in place, and
  # compressing it at once is then safe because nothing writes the copy.
  rule = file: {
    files = file.path;
    inherit (file)
      size
      rotate
      compress
      copytruncate
      ;
    delaycompress = file.compress && !file.copytruncate;
  };
in
{
  config = lib.mkIf cfg.enable (
    lib.mkMerge [
      {
        services.journald.settings.Journal = {
          SystemMaxUse = cfg.journal.maxUse;
          MaxRetentionSec = cfg.journal.maxRetention;
        };

        services.logrotate.settings = lib.mapAttrs (_: rule) cfg.files;
      }
      (lib.mkIf cfg.podLogs.enable {
        services.k3s.extraKubeletConfig = podLogs;
        services.rke2.extraKubeletConfig = podLogs;
      })
      # nixpkgs sets this rule's other values with mkDefault, so these win.
      (lib.mkIf (cfg.nginx.enable && config.services.nginx.enable) {
        services.logrotate.settings.nginx = {
          maxsize = cfg.nginx.maxSize;
          inherit (cfg.nginx) rotate;
        };
      })
      (lib.mkIf (cfg.nixBuildLogAge != null) {
        systemd.tmpfiles.rules = [ "e /nix/var/log/nix/drvs - - - ${cfg.nixBuildLogAge}" ];
      })
    ]
  );
}
