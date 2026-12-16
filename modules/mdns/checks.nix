# Eval-only checks of mDNS: resolved answers mDNS with LLMNR off by
# default, the firewall opens what is answered, NetworkManager's profiles
# say yes, and a service becomes a .dnssd file that restarts resolved.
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
        self.nixosModules.mdns
        extra
        {
          nixpkgs.hostPlatform = pkgs.stdenv.hostPlatform.system;
          boot.loader.grub.enable = false;
          fileSystems."/" = {
            device = "none";
            fsType = "tmpfs";
          };
          system.stateVersion = "26.11";
          losos.common.mdns = {
            enable = true;
          }
          // settings;
        }
      ];
    }).config;

  server = evaluate {
    services.web = ''
      Type=_http._tcp
      Port=80
    '';
  } { networking.networkmanager.enable = true; };
  desktop = evaluate {
    llmnr = true;
    openFirewall = false;
  } { };
  off = evaluate { enable = lib.mkForce false; } { };

  resolve = c: c.services.resolved.settings.Resolve;
  ports = c: c.networking.firewall.allowedUDPPorts;

  # A VM test needs KVM, so it is not in `nix flake check`:
  #   nix build .#checks.x86_64-linux.mdns-eval.vm
  vm = pkgs.testers.runNixOSTest (import ./vm-test.nix { inherit self; });

  check =
    name: assertions:
    assert lib.all lib.id assertions;
    pkgs.runCommand "mdns-${name}" { passthru = { inherit vm; }; } "touch $out";
in
{
  mdns-eval = check "eval" [
    (assertMsg server.services.resolved.enable "resolved is off")
    (assertMsg (resolve server).MulticastDNS "mDNS is off")
    (assertMsg (!(resolve server).LLMNR) "LLMNR is on by default")
    (assertMsg (ports server == [ 5353 ]) "the firewall does not let mDNS in")
    (assertMsg (
      server.networking.networkmanager.connectionConfig."connection.mdns" == 2
    ) "NetworkManager's profiles leave mDNS off")
    (assertMsg (hasInfix "Type=_http._tcp"
      server.environment.etc."systemd/dnssd/web.dnssd".text
    ) "the service is not announced")
    (assertMsg (lib.hasPrefix "[Service]\n"
      server.environment.etc."systemd/dnssd/web.dnssd".text
    ) "the .dnssd file has no [Service] section")
    (assertMsg (
      lib.length server.systemd.services.systemd-resolved.restartTriggers == 1
    ) "a changed service does not restart resolved")
    (assertMsg (resolve desktop).LLMNR "llmnr is not passed on")
    (assertMsg (!(lib.elem 5353 (ports desktop))) "openFirewall = false still opens a port")
    (assertMsg (
      !(desktop.networking.networkmanager.connectionConfig ? "connection.mdns")
    ) "NetworkManager is configured while off")
    (assertMsg (!off.services.resolved.enable) "the module acts while off")
  ];
}
