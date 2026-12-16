# Checks of the local copy of the binary caches: an evaluation (Nix asks
# the proxy alone, the LAN guard, the assertions) and nginx's own test of
# the configuration the module writes, with its paths moved into the
# build directory.
{
  pkgs,
  self,
  nixpkgs,
}:

let
  inherit (nixpkgs) lib;
  inherit (lib) assertMsg hasInfix;

  evaluate =
    settings: extra:
    (lib.nixosSystem {
      modules = [
        self.nixosModules.nix-cache
        extra
        {
          nixpkgs.hostPlatform = pkgs.stdenv.hostPlatform.system;
          boot.loader.grub.enable = false;
          fileSystems."/" = {
            device = "none";
            fsType = "tmpfs";
          };
          system.stateVersion = "26.11";
          services.resolved.enable = true;
          losos.common.nixCache = {
            enable = true;
          }
          // settings;
        }
      ];
    }).config;

  confOf = c: c.losos.common.nixCache.configText;

  alone = evaluate { trustedPublicKeys = [ "example-1:AAAA" ]; } { };
  shared = evaluate {
    shareOnLan = true;
    lanDeny = [ "10.42.0.0/16" ];
    peers = [ "http://neighbour.local:8790" ];
    upstreams = [
      "https://cache.nixos.org"
      "http://127.0.0.1:8790"
      "http://127.0.0.1:8787/sub/"
    ];
  } { };
  failed = c: lib.any (a: !a.assertion) c.assertions;
  empty = evaluate { upstreams = [ ]; } { };
  noResolved = evaluate { } { services.resolved.enable = lib.mkForce false; };
  badUrl = builtins.tryEval (confOf (evaluate { upstreams = [ "ftp://x" ]; } { }));

  aloneConf = confOf alone;
  sharedConf = confOf shared;

  # A VM test needs KVM, so it is not in `nix flake check`:
  #   nix build .#checks.x86_64-linux.nix-cache-eval.vm
  vm = pkgs.testers.runNixOSTest (import ./vm-test.nix { inherit self; });

  check =
    name: assertions:
    assert lib.all lib.id assertions;
    pkgs.runCommand "nix-cache-${name}" { passthru = { inherit vm; }; } "touch $out";
in
{
  nix-cache-eval = check "eval" [
    (assertMsg (
      alone.nix.settings.substituters == [ "http://127.0.0.1:8790" ]
    ) "Nix asks more than the copy")
    (assertMsg (lib.elem "example-1:AAAA" alone.nix.settings.extra-trusted-public-keys) "the keys are not trusted")
    (assertMsg (hasInfix "listen 127.0.0.1:8790;" aloneConf) "the proxy listens beyond loopback")
    (assertMsg (!(hasInfix "192.168.0.0/16" aloneConf)) "the LAN is let in without shareOnLan")
    (assertMsg (hasInfix "listen 8790;" sharedConf) "shareOnLan does not listen on the LAN")
    (assertMsg (lib.elem 8790 shared.networking.firewall.allowedTCPPorts) "shareOnLan does not open the port")
    (assertMsg (
      builtins.match ".*deny 10.42.0.0/16;[^@]*allow 10.0.0.0/8;.*" sharedConf != null
    ) "lanDeny is not checked before the private ranges")
    (assertMsg (
      hasInfix "@source2" sharedConf && !(hasInfix "@source3" sharedConf)
    ) "the proxy's own address is asked as an upstream")
    (assertMsg (hasInfix "set $losos_source_host \"neighbour.local:8790\"" sharedConf) "the peer is not first")
    (assertMsg (hasInfix "http://$losos_source_host/sub$uri" sharedConf) "an upstream's path is lost")
    (assertMsg (failed empty) "no sources is accepted")
    (assertMsg (failed noResolved) "the stub resolver is used with resolved off")
    (assertMsg (!(failed alone)) "a sound configuration is refused")
    (assertMsg (!badUrl.success) "an ftp:// upstream is accepted")
  ];

  nix-cache-nginx = pkgs.runCommand "nix-cache-nginx" { nativeBuildInputs = [ pkgs.nginx ]; } ''
    for conf in ${pkgs.writeText "alone.conf" aloneConf} ${pkgs.writeText "shared.conf" sharedConf}; do
      mkdir -p cache/tmp cache/store run
      sed -e "s#/var/cache/losos-nix-cache#$PWD/cache#g" \
          -e "s#/run/losos-nix-cache#$PWD/run#g" \
          -e "s#syslog:server=unix:/run/systemd/journal/dev-log,nohostname,tag=losos_nix_cache#/dev/stderr#" \
          "$conf" > nginx.conf
      nginx -t -e stderr -c "$PWD/nginx.conf"
    done
    touch $out
  '';
}
