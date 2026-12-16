# What losos.common.mdns sets: resolved with mDNS on, NetworkManager's
# profiles saying yes on every link, the firewall, and the .dnssd files.
{ config, lib, ... }:

let
  cfg = config.losos.common.mdns;
  file = name: "systemd/dnssd/${name}.dnssd";
in
{
  config = lib.mkIf cfg.enable {
    services.resolved = {
      enable = true;
      settings.Resolve = {
        MulticastDNS = true;
        LLMNR = cfg.llmnr;
      };
    };

    # With resolved, NetworkManager leaves a link's mDNS to resolved's
    # per-link setting unless a profile says otherwise. "yes" (2) on every
    # profile, including the "Wired connection 1" it makes for a NIC it has
    # never seen, keeps mDNS on with no interface list: the NIC is eno1 on
    # one machine and enp0s31f6 on the next.
    networking.networkmanager.connectionConfig."connection.mdns" =
      lib.mkIf config.networking.networkmanager.enable 2;

    networking.firewall.allowedUDPPorts = lib.mkIf cfg.openFirewall (
      [ 5353 ] ++ lib.optional cfg.llmnr 5355
    );

    environment.etc = lib.mapAttrs' (
      name: text: lib.nameValuePair (file name) { text = "[Service]\n${text}"; }
    ) cfg.services;
    systemd.services.systemd-resolved.restartTriggers = lib.mapAttrsToList (
      name: _: config.environment.etc.${file name}.source
    ) cfg.services;
  };
}
