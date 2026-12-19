# Eval-only checks of TLS groups: nginx with the default list gets the
# directive in both HTTP and stream contexts, a custom list replaces it,
# and nginx off or the module disabled writes no directive.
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
        self.nixosModules.tls-groups
        extra
        {
          nixpkgs.hostPlatform = pkgs.stdenv.hostPlatform.system;
          boot.loader.grub.enable = false;
          fileSystems."/" = {
            device = "none";
            fsType = "tmpfs";
          };
          system.stateVersion = "26.11";
          losos.common.tlsGroups = {
            enable = true;
          }
          // settings;
        }
      ];
    }).config;

  nginxOn = evaluate { } { services.nginx.enable = true; };
  nginxOff = evaluate { } { };
  off = evaluate { enable = lib.mkForce false; } { services.nginx.enable = true; };
  custom = evaluate { groups = "X25519:prime256v1"; } { services.nginx.enable = true; };

  groups = "X25519MLKEM768:X25519:prime256v1:secp384r1";
  http = c: c.services.nginx.appendHttpConfig;
  stream = c: c.services.nginx.streamConfig;
  declared = c: hasInfix "ssl_ecdh_curve" (http c) || hasInfix "ssl_ecdh_curve" (stream c);

  check =
    name: assertions:
    assert lib.all lib.id assertions;
    pkgs.runCommand "tls-groups-${name}" { } "touch $out";
in
{
  tls-groups-eval = check "eval" [
    (assertMsg (
      hasInfix "ssl_ecdh_curve ${groups};" (http nginxOn)
    ) "the HTTP context does not set the groups")
    (assertMsg (
      hasInfix "ssl_ecdh_curve ${groups};" (stream nginxOn)
    ) "the stream context does not set the groups")
    (assertMsg (
      !(declared nginxOff)
    ) "nginx off still gets the directive")
    (assertMsg (
      !(declared off)
    ) "the disabled module still sets the directive")
    (assertMsg (
      hasInfix "ssl_ecdh_curve X25519:prime256v1;" (http custom)
      && hasInfix "ssl_ecdh_curve X25519:prime256v1;" (stream custom)
    ) "the custom groups are not used")
    (assertMsg (
      !(hasInfix "X25519MLKEM768" (http custom))
    ) "the default groups remain with custom groups")
  ];
}
