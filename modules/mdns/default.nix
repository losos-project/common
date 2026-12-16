# mDNS and DNS-SD through systemd-resolved, under losos.common.mdns:
# `<hostName>.local` and the services the system announces.
#
# resolved and not Avahi: it is the responder a NixOS system already ships,
# sandboxed by its upstream unit, with no D-Bus publishing API for anything
# else on the machine to announce through. Avahi does not run beside it:
# two responders on UDP 5353 answer every query twice.
{
  key = "losos-common-mdns";
  _file = ./default.nix;
  imports = [
    ./options.nix
    ./resolved.nix
  ];
}
