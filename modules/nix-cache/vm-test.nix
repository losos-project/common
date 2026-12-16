# Three machines on one LAN. `upstream` stands in for cache.nixos.org: an
# nginx over a file:// binary cache signed with a key made at the start,
# plus one path signed by a stranger. `first` keeps a copy and shares it;
# `second` names `first` as its peer. It proves that a path fetched once
# is served again after it leaves the store, with upstream off and after a
# restart; that a peer gets it over the LAN; that the narinfo keeps
# upstream's signature and a stranger's path is refused; and that a
# source outside the private ranges is turned away.
{ self }:

{
  name = "nix-cache";

  nodes =
    let
      machine = settings: {
        imports = [ self.nixosModules.nix-cache ];
        services.resolved.enable = true;
        losos.common.nixCache = {
          enable = true;
          upstreams = [ "http://upstream" ];
          # The default floor of 4g is more than a test disk has free, and
          # nginx's cache manager would empty the copy to reach it.
          maxSize = "64m";
          minFree = "16m";
        }
        // settings;
        # The key is made at run time; the script writes it here.
        nix.extraOptions = "!include /var/lib/test/keys.conf";
        virtualisation.memorySize = 1024;
      };
    in
    {
      upstream =
        { pkgs, ... }:
        {
          system.extraDependencies = [
            pkgs.hello
            pkgs.figlet
          ];
          nix.settings.experimental-features = [ "nix-command" ];
          services.nginx = {
            enable = true;
            virtualHosts.upstream = {
              default = true;
              root = "/srv/cache";
            };
          };
          systemd.tmpfiles.rules = [ "d /srv/cache 0755 root root -" ];
          networking.firewall.allowedTCPPorts = [ 80 ];
        };
      first = machine { shareOnLan = true; };
      second = machine { peers = [ "http://first:8790" ]; };
    };

  testScript =
    { nodes, ... }:
    let
      inherit (nodes.upstream.nixpkgs) pkgs;
    in
    ''
      HELLO, ROGUE = "${pkgs.hello}", "${pkgs.figlet}"

      def trust(m):
          m.succeed(
              "mkdir -p /var/lib/test && "
              f"echo 'extra-trusted-public-keys = {PUB}' > /var/lib/test/keys.conf && "
              "systemctl restart nix-daemon.service"
          )

      def forget(m, path):
          m.succeed(f"nix-store --delete {path} && rm -rf /root/.cache/nix")
          m.fail(f"nix-store --check-validity {path}")

      with subtest("upstream publishes a signed path and one a stranger signed"):
          upstream.start()
          upstream.wait_for_open_port(80)
          upstream.succeed(
              "nix key generate-secret --key-name test-cache-1 > /root/sk",
              "nix key convert-secret-to-public < /root/sk > /root/pub",
              "nix key generate-secret --key-name stranger-1 > /root/stranger",
              f"nix copy --to 'file:///srv/cache?compression=none&secret-key=/root/sk' {HELLO}",
              f"nix copy --to 'file:///srv/cache?compression=none&secret-key=/root/stranger' {ROGUE}",
              "chmod -R a+rX /srv/cache",
          )
          PUB = upstream.succeed("cat /root/pub").strip()

      with subtest("the first fetch comes from upstream and is kept"):
          first.start()
          first.wait_for_open_port(8790)
          trust(first)
          subs = first.succeed("nix --extra-experimental-features nix-command config show substituters")
          assert subs.split() == ["http://127.0.0.1:8790"], subs
          first.succeed(f"nix-store --realise {HELLO}")
          first.succeed("journalctl -t losos_nix_cache -o cat | grep -q cache=MISS")

      with subtest("the narinfo keeps upstream's signature"):
          h = HELLO.removeprefix("/nix/store/")[:32]
          ours = first.succeed(f"curl -sf http://127.0.0.1:8790/{h}.narinfo | grep '^Sig:'")
          theirs = upstream.succeed(f"grep '^Sig:' /srv/cache/{h}.narinfo")
          assert ours == theirs, (ours, theirs)

      with subtest("after it leaves the store, it comes back with upstream off"):
          upstream.succeed("systemctl stop nginx.service")
          forget(first, HELLO)
          first.succeed(f"nix-store --realise {HELLO}")
          first.succeed("journalctl -t losos_nix_cache -o cat | grep -q cache=HIT")

      with subtest("the copy survives a restart"):
          first.shutdown()
          first.start()
          first.wait_for_open_port(8790)
          forget(first, HELLO)
          first.succeed(f"nix-store --realise {HELLO}")

      with subtest("a peer gets the path over the LAN"):
          second.start()
          second.wait_for_open_port(8790)
          trust(second)
          second.succeed(f"nix-store --realise {HELLO}")

      with subtest("a peer's request is not passed to the peer's peers"):
          # A path nobody has: asked as a peer, the second machine goes
          # straight to upstream and never back to the first.
          gone = "0" * 32 + ".narinfo"
          code = second.succeed(
              "curl -s -o /dev/null -w '%{http_code}' -H 'X-Losos-Nix-Cache-Hop: 1' "
              f"http://127.0.0.1:8790/{gone}"
          )
          assert code == "404", code
          line = second.succeed(f"journalctl -t losos_nix_cache -o cat | grep '{gone}' | tail -n1")
          assert "192.168.1.1:8790" not in line, line

      with subtest("a path a stranger signed is refused"):
          upstream.succeed("systemctl start nginx.service")
          upstream.wait_for_open_port(80)
          out = first.fail(f"nix-store --realise {ROGUE} 2>&1")
          assert "not signed by any of the keys" in out, out

      with subtest("only loopback and private addresses are let in"):
          first.succeed("ip addr add 100.64.0.9/24 dev eth1")
          code = first.succeed(
              "curl -s -o /dev/null -w '%{http_code}' --interface 100.64.0.9 "
              "http://192.168.1.1:8790/nix-cache-info"
          )
          assert code == "403", code
          first.fail("curl -sf --max-time 5 http://second:8790/nix-cache-info")
    '';
}
