# The options of the local copy of the binary caches, under
# losos.common.nixCache.
{ lib, ... }:

let
  inherit (lib) mkOption mkEnableOption types;
  size = types.strMatching "[1-9][0-9]*[kmg]";
in
{
  options.losos.common.nixCache = {
    enable = mkEnableOption ''
      a local copy of every store path the machine downloads: Nix
      substitutes only from a caching proxy on loopback, which asks
      {option}`losos.common.nixCache.peers` and then
      {option}`losos.common.nixCache.upstreams` and keeps each answer in
      `/var/cache/losos-nix-cache`. That directory must outlive a reboot
      (on a tmpfs root, persist it), or the copy starts empty each boot'';

    port = mkOption {
      type = types.port;
      default = 8790;
      description = "Port of the proxy, on loopback (and on the LAN with {option}`shareOnLan`).";
    };

    maxSize = mkOption {
      type = size;
      default = "8g";
      example = "20g";
      description = ''
        Most disk space the copy may take, as nginx sizes (`512m`, `8g`).
        Past it the least recently used paths are deleted first.
      '';
    };

    minFree = mkOption {
      type = size;
      default = "4g";
      description = ''
        Free space the copy always leaves on its file system. Below it the
        least recently used paths go until there is this much again,
        whatever {option}`maxSize` says, so people's files come first.
      '';
    };

    upstreams = mkOption {
      type = types.listOf types.str;
      default = [ "https://cache.nixos.org" ];
      example = [
        "https://cache.nixos.org"
        "http://127.0.0.1:8787"
      ];
      description = ''
        Binary caches asked, in this order, for a path the copy does not
        have; the first that has it wins. Each is `http://` or `https://`
        with an optional path. The proxy's own address is left out if
        listed. Their keys go in {option}`trustedPublicKeys` (or in
        nix.settings), or Nix refuses what they serve.
      '';
    };

    peers = mkOption {
      type = types.listOf types.str;
      default = [ ];
      example = [ "http://other-machine.local:8790" ];
      description = ''
        Copies on other machines ({option}`shareOnLan` on there), asked
        before {option}`upstreams`. A peer that lacks a path fetches it
        from its own upstreams and keeps it, but never asks its own peers
        for a peer, so two machines that name each other do not loop.
      '';
    };

    shareOnLan = mkOption {
      type = types.bool;
      default = false;
      description = ''
        Whether the proxy also answers private (RFC 1918) addresses, so
        several machines in one home download each update once, and the
        port is opened in the firewall. What it holds is public software,
        signed by the caches it came from, and every user checks it.
      '';
    };

    lanDeny = mkOption {
      type = types.listOf types.str;
      default = [ ];
      example = [ "10.42.0.0/16" ];
      description = ''
        Private ranges refused even with {option}`shareOnLan`, checked
        before the RFC 1918 ranges are let in: a container network inside
        10.0.0.0/8, for instance, whose members are not the LAN.
      '';
    };

    trustedPublicKeys = mkOption {
      type = types.listOf types.str;
      default = [ ];
      description = ''
        Keys added to `nix.settings.extra-trusted-public-keys` for the
        upstreams beyond cache.nixos.org. Nix checks every path the proxy
        returns against the trusted keys, whoever served it.
      '';
    };

    configText = mkOption {
      type = types.lines;
      internal = true;
      readOnly = true;
      description = "The proxy's nginx configuration, as the module writes it; for checks.";
    };

    resolver = mkOption {
      type = types.str;
      default = "127.0.0.53";
      description = ''
        The DNS server nginx asks for the upstreams' and peers' names, per
        request, so a machine that boots offline still starts the proxy.
        The default is systemd-resolved's stub, which also answers `.local`
        names over mDNS and reads /etc/hosts; it needs resolved on.
      '';
    };
  };
}
