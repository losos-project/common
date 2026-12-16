# Two machines on one network with nothing but this module: each resolves
# the other's `<hostName>.local`, one browses the service the other
# announces, and LLMNR stays off unless asked for.
{ self }:

let
  machine =
    extra:
    { ... }:
    {
      imports = [ self.nixosModules.mdns ];
      losos.common.mdns = {
        enable = true;
      }
      // extra;
    };
in
{
  name = "mdns";

  nodes = {
    server = machine {
      services.example = ''
        Name=example on %H
        Type=_example._tcp
        Port=8080
        TxtText=path=/
      '';
    };
    desktop = machine { llmnr = true; };
  };

  testScript = ''
    start_all()
    for m in (server, desktop):
        m.wait_for_unit("systemd-resolved.service")
        m.wait_for_unit("multi-user.target")

    desktop.wait_until_succeeds("resolvectl query -p mdns server.local", timeout=120)
    server.wait_until_succeeds("resolvectl query -p mdns desktop.local", timeout=120)

    found = desktop.wait_until_succeeds(
        "resolvectl service 'example on server' _example._tcp local", timeout=120
    )
    assert "path=/" in found, found
    assert ":8080" in found or "8080" in found, found

    server.fail("ss -lnu | grep -q ':5355 '")
    desktop.succeed("ss -lnu | grep -q ':5355 '")
  '';
}
