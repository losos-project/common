# The options of Tor and I2P addresses, under losos.common.hiddenServices.
{ lib, ... }:

let
  inherit (lib) mkOption mkEnableOption types;

  service = types.submodule {
    options = {
      id = mkOption {
        type = types.strMatching "[a-z0-9]([a-z0-9.-]{0,62}[a-z0-9])?";
        description = "The service's name: it becomes part of a file name and of its keys' name.";
      };
      http = mkOption {
        type = types.port;
        description = "Where port 80 of the address is delivered, on 127.0.0.1.";
      };
      https = mkOption {
        type = types.port;
        description = "Where port 443 of the address is delivered, on 127.0.0.1.";
      };
    };
  };
in
{
  options.losos.common.hiddenServices = {
    tor.enable = mkEnableOption "an onion address for each service, through Tor";

    i2p = {
      enable = mkEnableOption "a .b32.i2p address for each service, through i2pd";

      hops = mkOption {
        type = types.nullOr types.ints.positive;
        default = null;
        description = ''
          The length of the services' I2P tunnels, null for i2pd's default
          (3). Only a private test network, with too few routers for three,
          needs it.
        '';
      };

      bandwidth = mkOption {
        type = types.str;
        default = "L";
        description = ''
          i2pd's bandwidth class for other people's tunnels. `L` (32 KB/s)
          suits a machine on a home line: not a relay, but still taking part.
        '';
      };
    };

    services = mkOption {
      type = types.listOf service;
      default = [ ];
      example = [
        {
          id = "front";
          http = 8480;
          https = 8443;
        }
      ];
      description = ''
        The services to publish, when the list is fixed at build time.
        Ignored when {option}`servicesFile` is set.
      '';
    };

    servicesFile = mkOption {
      type = types.nullOr types.str;
      default = null;
      example = "/var/lib/example/hidden-services.json";
      description = ''
        A JSON file holding the list, for one that changes while the
        system runs: the sync runs again whenever it changes. Entries that
        are not a plain id and two ports are dropped.
      '';
    };

    addressesFile = mkOption {
      type = types.str;
      default = "/var/lib/losos-hidden/addresses.json";
      readOnly = true;
      description = ''
        Where the addresses land, by service id, `null` for one a daemon
        has not made yet. The keys live under /var/lib/tor and
        /var/lib/i2pd; on a tmpfs root persist those and /var/lib/losos-hidden
        or the addresses change at every boot.
      '';
    };
  };
}
