# Tor and I2P addresses for a machine's services, under
# losos.common.hiddenServices.
#
# Nix does not write Tor's or I2P's service configuration: a server
# publishes a fixed list, but a gateway publishes one per machine it
# routes, which changes while it runs. So the system hands over a list,
#
#   [ { "id": "front", "http": 8480, "https": 8443 }, ... ]
#
# as Nix data or as a file another program writes, and `losos-hidden-sync`
# turns it into a torrc fragment and an i2pd tunnels file, reloads the
# daemon whose file changed, and collects the addresses the daemons made:
#
#   { "front": { "tor": "<56>.onion", "i2p": "<52>.b32.i2p" } }
#
# Each service gets ports 80 and 443 on its address, delivered to
# 127.0.0.1:<http> and 127.0.0.1:<https>. What listens there, and any TLS
# for 443, is the system's own. Keys stay when a service leaves the list,
# so one that comes back gets the address it had.
{
  key = "losos-common-hidden-services";
  _file = ./default.nix;
  imports = [
    ./options.nix
    ./daemons.nix
  ];
}
