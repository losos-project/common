# The options of mDNS, under losos.common.mdns.
{ lib, ... }:

let
  inherit (lib) mkOption mkEnableOption types;
in
{
  options.losos.common.mdns = {
    enable = mkEnableOption ''
      mDNS and DNS-SD through systemd-resolved on every network interface,
      with {option}`losos.common.mdns.services` announced'';

    services = mkOption {
      type = types.attrsOf types.lines;
      default = { };
      example = {
        http = ''
          Name=%H
          Type=_http._tcp
          Port=80
        '';
      };
      description = ''
        DNS-SD services to announce, by file name: the `[Service]` section
        of a systemd.dnssd(5) file, written to
        `/etc/systemd/dnssd/<name>.dnssd`. resolved reads these once, at
        start, so it restarts when one changes.
      '';
    };

    llmnr = mkOption {
      type = types.bool;
      default = false;
      description = ''
        Whether resolved also answers LLMNR, the Windows LAN's name
        protocol, on UDP and TCP 5355. Off on a server that nothing finds
        that way (one listener fewer); on for a desktop that Windows
        machines on the same network look up by name.
      '';
    };

    openFirewall = mkOption {
      type = types.bool;
      default = true;
      description = ''
        Whether UDP 5353 (and 5355 with {option}`llmnr`) is opened in the
        firewall. Without it the machine asks but nobody hears it answer.
      '';
    };
  };
}
