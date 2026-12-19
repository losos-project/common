# The nginx wiring of losos.common.tlsGroups: one directive in each
# context, when nginx is enabled.
{ config, lib, ... }:

let
  cfg = config.losos.common.tlsGroups;
in
{
  config = lib.mkIf (cfg.enable && config.services.nginx.enable) {
    services.nginx.appendHttpConfig = ''
      ssl_ecdh_curve ${cfg.groups};
    '';
    services.nginx.streamConfig = ''
      ssl_ecdh_curve ${cfg.groups};
    '';
  };
}
