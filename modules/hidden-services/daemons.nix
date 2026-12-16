# What losos.common.hiddenServices sets: the sync before the daemons and
# on a timer, Tor reading its fragment through `%include`, and i2pd with
# its tunnels directory and no proxy or console for anything on the
# machine to use.
#
# Neither daemon opens a port: both reach their networks outbound, and
# I2P runs firewalled, through introducers. Tor's SOCKS port stays off
# (nixpkgs' default without services.tor.client).
{
  config,
  lib,
  pkgs,
  ...
}:

let
  cfg = config.losos.common.hiddenServices;
  on = cfg.tor.enable || cfg.i2p.enable;
  state = "/var/lib/losos-hidden";
  torDir = "${state}/tor";
  i2pdDir = "${state}/i2pd";
  servicesFile =
    if cfg.servicesFile != null then
      cfg.servicesFile
    else
      pkgs.writeText "losos-hidden-services.json" (builtins.toJSON cfg.services);
  sync = import ./sync.nix {
    inherit lib pkgs;
    tor = cfg.tor.enable;
    i2p = cfg.i2p.enable;
    inherit (cfg.i2p) hops;
  };
  daemons = lib.optional cfg.tor.enable "tor.service" ++ lib.optional cfg.i2p.enable "i2pd.service";
in
{
  config = lib.mkIf on (
    lib.mkMerge [
      {
        systemd.tmpfiles.rules = [
          "d ${state} 0755 root root - -"
          "d ${torDir} 0755 root root - -"
          "d ${i2pdDir} 0755 root root - -"
          # Never an empty directory for Tor's `%include`.
          "f ${torDir}/services.conf 0644 root root - -"
          "f ${i2pdDir}/services.conf 0644 root root - -"
        ];

        # Once before the daemons start, so they come up with the services
        # in their files, then when the list changes and every half minute:
        # an address appears a moment after its daemon reads the file.
        systemd.services.losos-hidden-sync = {
          description = "Tor and I2P addresses for this machine's services";
          wantedBy = [ "multi-user.target" ];
          before = daemons;
          after = [ "systemd-tmpfiles-setup.service" ];
          serviceConfig = {
            Type = "oneshot";
            ExecStart = "${sync}/bin/losos-hidden-sync ${servicesFile}";
          };
        };
        systemd.timers.losos-hidden-sync = {
          wantedBy = [ "timers.target" ];
          timerConfig = {
            OnActiveSec = "20s";
            OnUnitInactiveSec = "30s";
          };
        };
        systemd.paths.losos-hidden-sync = {
          wantedBy = [ "paths.target" ];
          pathConfig.PathChanged = servicesFile;
        };
      }
      # Tor runs in its own RootDirectory, which sees only what is bound in.
      (lib.mkIf cfg.tor.enable {
        services.tor = {
          enable = true;
          settings."%include" = "${torDir}/";
        };
        systemd.services.tor = {
          after = [ "losos-hidden-sync.service" ];
          serviceConfig.BindReadOnlyPaths = [ torDir ];
        };
      })
      (lib.mkIf cfg.i2p.enable {
        services.i2pd = {
          enable = true;
          settings = {
            tunnelsdir = i2pdDir;
            inherit (cfg.i2p) bandwidth;
            http.enabled = false;
            httpproxy.enabled = false;
            socksproxy.enabled = false;
          };
        };
        systemd.services.i2pd = {
          after = [ "losos-hidden-sync.service" ];
          # i2pd re-reads its tunnels on SIGHUP: new ones start, gone ones
          # stop, the rest carry on.
          serviceConfig.ExecReload = "${pkgs.coreutils}/bin/kill -HUP $MAINPID";
        };
      })
    ]
  );
}
