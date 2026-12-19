# The options of TLS key-exchange groups, under losos.common.tlsGroups.
{ lib, ... }:

let
  inherit (lib) mkOption mkEnableOption types;
in
{
  options.losos.common.tlsGroups = {
    enable = mkEnableOption ''
      the TLS key-exchange groups offered by every nginx listener: the
      hybrid X25519MLKEM768 first, then X25519 and the two NIST curves'';

    groups = mkOption {
      type = types.str;
      default = "X25519MLKEM768:X25519:prime256v1:secp384r1";
      description = ''
        The colon-separated `ssl_ecdh_curve` list, in preference order.
        Written to both the HTTP and stream configurations of nginx.
      '';
    };
  };
}
