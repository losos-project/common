# What losos.common.nixCache sets: Nix substitutes from the proxy alone,
# and the proxy is a sandboxed nginx as its own account with nothing but
# its cache directory. Its own nginx and not a server in the system's: a
# mistake in a cache location must not take another site down with it.
{
  config,
  lib,
  pkgs,
  ...
}:

let
  cfg = config.losos.common.nixCache;
  front = "http://127.0.0.1:${toString cfg.port}";
  dir = "/var/cache/losos-nix-cache";

  parse =
    option: url:
    let
      m = builtins.match "(https?)://([^/]+)(/.*)?" url;
      path = lib.removeSuffix "/" (if m == null || lib.elemAt m 2 == null then "" else lib.elemAt m 2);
    in
    if m == null then
      throw "losos.common.nixCache.${option}: `${url}` is not an http:// or https:// address"
    else
      {
        scheme = lib.elemAt m 0;
        host = lib.elemAt m 1;
        inherit path;
      };

  sources =
    map (u: parse "peers" u // { peer = true; }) cfg.peers
    ++ map (u: parse "upstreams" u // { peer = false; }) (lib.remove front cfg.upstreams);

  nginxConf = pkgs.writeText "losos-nix-cache.conf" cfg.configText;
  configText = import ./nginx-conf.nix {
    inherit
      lib
      pkgs
      cfg
      dir
      sources
      ;
    inherit (config.security.pki) caBundle;
  };
in
{
  config = lib.mkIf cfg.enable {
    losos.common.nixCache.configText = configText;

    assertions = [
      {
        assertion = sources != [ ];
        message = "losos.common.nixCache has no peers and no upstreams: it would answer every path with a 404.";
      }
      {
        assertion = cfg.resolver == "127.0.0.53" -> config.services.resolved.enable;
        message = "losos.common.nixCache resolves names through systemd-resolved's stub (127.0.0.53), and services.resolved is off.";
      }
    ];

    # Only the copy, which asks everyone else. mkForce keeps nixpkgs'
    # cache.nixos.org off the list: every miss would be asked twice.
    nix.settings = {
      substituters = lib.mkForce [ front ];
      extra-trusted-public-keys = cfg.trustedPublicKeys;
    };

    users.users.losos-nix-cache = {
      isSystemUser = true;
      group = "losos-nix-cache";
      description = "Local copy of the Nix binary caches";
    };
    users.groups.losos-nix-cache = { };

    networking.firewall.allowedTCPPorts = lib.mkIf cfg.shareOnLan [ cfg.port ];

    systemd.services.losos-nix-cache = {
      description = "Local copy of the Nix binary caches";
      wantedBy = [ "multi-user.target" ];
      after = [
        "network.target"
        "nss-lookup.target"
      ];
      # /var/cache must be the persistent one, not a tmpfs root's.
      unitConfig.RequiresMountsFor = [ dir ];
      serviceConfig = {
        ExecStart = "${pkgs.nginx}/bin/nginx -c ${nginxConf} -e stderr";
        ExecReload = "${pkgs.coreutils}/bin/kill -HUP $MAINPID";
        Restart = "on-failure";
        RestartSec = 3;
        User = "losos-nix-cache";
        Group = "losos-nix-cache";
        CacheDirectory = [
          "losos-nix-cache"
          "losos-nix-cache/store"
          "losos-nix-cache/tmp"
        ];
        CacheDirectoryMode = "0700";
        RuntimeDirectory = "losos-nix-cache";
        UMask = "0077";
        NoNewPrivileges = true;
        ProtectSystem = "strict";
        ProtectHome = true;
        PrivateTmp = true;
        PrivateDevices = true;
        ProtectKernelTunables = true;
        ProtectKernelModules = true;
        ProtectKernelLogs = true;
        ProtectControlGroups = true;
        ProtectClock = true;
        ProtectHostname = true;
        ProtectProc = "invisible";
        RestrictNamespaces = true;
        RestrictRealtime = true;
        RestrictSUIDSGID = true;
        LockPersonality = true;
        MemoryDenyWriteExecute = true;
        CapabilityBoundingSet = "";
        RestrictAddressFamilies = [
          "AF_UNIX"
          "AF_INET"
          "AF_INET6"
        ];
        SystemCallArchitectures = "native";
        SystemCallFilter = [
          "@system-service"
          "~@privileged"
        ];
      };
    };
  };
}
