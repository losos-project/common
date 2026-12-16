# Checks of Tor and I2P addresses: an evaluation (the daemons, the
# fragment and tunnels directory, the proxies off, a list from Nix or a
# file), and the sync run in the build sandbox over a list with bad
# entries, a Tor hostname and an I2P keys file whose address is computed
# here independently.
{
  pkgs,
  self,
  nixpkgs,
}:

let
  inherit (nixpkgs) lib;
  inherit (lib) assertMsg hasInfix;

  evaluate =
    settings:
    (lib.nixosSystem {
      modules = [
        self.nixosModules.hidden-services
        {
          nixpkgs.hostPlatform = pkgs.stdenv.hostPlatform.system;
          boot.loader.grub.enable = false;
          fileSystems."/" = {
            device = "none";
            fsType = "tmpfs";
          };
          system.stateVersion = "26.11";
          losos.common.hiddenServices = settings;
        }
      ];
    }).config;

  both = evaluate {
    tor.enable = true;
    i2p.enable = true;
    services = [
      {
        id = "front";
        http = 8480;
        https = 8443;
      }
    ];
  };
  fromFile = evaluate {
    tor.enable = true;
    servicesFile = "/var/lib/example/services.json";
  };
  off = evaluate { services = [ ]; };
  badId =
    builtins.tryEval
      (evaluate {
        tor.enable = true;
        services = [
          {
            id = "../x";
            http = 1;
            https = 2;
          }
        ];
      }).systemd.services.losos-hidden-sync.serviceConfig.ExecStart;

  exec = c: c.systemd.services.losos-hidden-sync.serviceConfig.ExecStart;
  i2pd = both.services.i2pd.settings;

  sync = import ./sync.nix {
    inherit lib pkgs;
    tor = true;
    i2p = true;
    hops = 1;
  };

  check =
    name: assertions:
    assert lib.all lib.id assertions;
    pkgs.runCommand "hidden-services-${name}" { } "touch $out";
in
{
  hidden-services-eval = check "eval" [
    (assertMsg both.services.tor.enable "Tor is off")
    (assertMsg (
      both.services.tor.settings."%include" == "/var/lib/losos-hidden/tor/"
    ) "Tor does not read the fragment")
    (assertMsg (lib.elem "/var/lib/losos-hidden/tor" both.systemd.services.tor.serviceConfig.BindReadOnlyPaths) "Tor's root directory cannot see the fragment")
    (assertMsg (!(both.services.tor.client.enable)) "Tor offers a SOCKS port")
    (assertMsg (i2pd.tunnelsdir == "/var/lib/losos-hidden/i2pd") "i2pd does not read the tunnels")
    (assertMsg (
      !i2pd.http.enabled && !i2pd.httpproxy.enabled && !i2pd.socksproxy.enabled
    ) "i2pd offers a console or a proxy")
    (assertMsg (i2pd.bandwidth == "L") "i2pd's bandwidth class changed")
    (assertMsg (lib.elem "i2pd.service" both.systemd.services.losos-hidden-sync.before) "the daemons can start before the sync")
    (assertMsg (lib.hasSuffix " /var/lib/example/services.json" (exec fromFile)) "the services file is not handed to the sync")
    (assertMsg (
      fromFile.systemd.paths.losos-hidden-sync.pathConfig.PathChanged == "/var/lib/example/services.json"
    ) "a changed services file is not noticed")
    (assertMsg (!(fromFile.services.i2pd.enable)) "i2pd runs with only Tor on")
    (assertMsg (!(off.systemd.services ? losos-hidden-sync)) "the sync runs with both off")
    (assertMsg (!badId.success) "an id that is a path is accepted")
    (assertMsg (hasInfix "losos-hidden-services.json" (exec both)) "the Nix list is not handed over")
  ];

  hidden-services-sync =
    pkgs.runCommand "hidden-services-sync"
      {
        nativeBuildInputs = [
          pkgs.jq
          pkgs.python3
        ];
      }
      ''
        export LOSOS_HIDDEN_STATE=$PWD/state LOSOS_HIDDEN_TOR_KEYS=$PWD/tor
        export LOSOS_HIDDEN_I2P_KEYS="$PWD/none $PWD/i2pd"
        mkdir -p tor/losos-front i2pd
        onion=$(printf 'a%.0s' $(seq 56)).onion
        printf '%s\n' "$onion" > tor/losos-front/hostname
        # 387 bytes of destination with a 2-byte certificate payload, then
        # the private keys, which the address must not cover.
        python3 -c '
        import hashlib, base64, sys
        d = bytes(range(256)) + bytes(129)
        d = d[:385] + (2).to_bytes(2, "big") + b"xy"
        open("i2pd/losos-front.dat", "wb").write(d + b"private")
        print(base64.b32encode(hashlib.sha256(d).digest()).decode().rstrip("=").lower() + ".b32.i2p")
        ' > want-i2p
        cat > services.json <<'JSON'
        [ { "id": "front", "http": 8480, "https": 8443 },
          { "id": "../etc", "http": 1, "https": 2 },
          { "id": "half", "http": 80 },
          { "id": "front", "http": 1, "https": 2 } ]
        JSON

        ${sync}/bin/losos-hidden-sync services.json > first
        grep -q '^addresses:' first
        jq -e --arg o "$onion" --arg i "$(cat want-i2p)" \
          '. == {front: {tor: $o, i2p: $i}}' state/addresses.json
        grep -qx 'HiddenServicePort 443 127.0.0.1:8443' state/tor/services.conf
        grep -qx 'HiddenServiceDir /var/lib/tor/onion/losos-front' state/tor/services.conf
        ! grep -q 'etc\|half' state/tor/services.conf state/i2pd/services.conf
        grep -qx 'inbound.length = 1' state/i2pd/services.conf
        grep -qx 'keys = losos-front.dat' state/i2pd/services.conf

        # Nothing changed, so nothing is written or announced.
        ${sync}/bin/losos-hidden-sync services.json > second
        ! grep -q '^addresses:' second

        # A service that has no address yet reads null.
        echo '[{"id":"new","http":1,"https":2}]' > services.json
        ${sync}/bin/losos-hidden-sync services.json
        jq -e '. == {new: {tor: null, i2p: null}}' state/addresses.json
        touch $out
      '';
}
