# Checks of the boot-time wipe: the unit's place in the boot (eval), and
# the script run on a made-up volume in the build sandbox, which shows the
# keep-list, the emptied and removed paths, the new history and the marker.
{
  pkgs,
  self,
  nixpkgs,
}:

let
  inherit (nixpkgs) lib;
  inherit (lib) assertMsg;

  evaluate =
    settings:
    (lib.nixosSystem {
      modules = [
        self.nixosModules.factory-wipe
        {
          nixpkgs.hostPlatform = pkgs.stdenv.hostPlatform.system;
          fileSystems."/" = {
            device = "none";
            fsType = "tmpfs";
          };
          boot.loader.grub.devices = [ "nodev" ];
          system.stateVersion = "26.11";
          losos.common.factoryWipe = {
            enable = true;
          }
          // settings;
        }
      ];
    }).config;

  plain = evaluate { };
  unit = plain.systemd.services.losos-factory-wipe;

  # A volume under /tmp, which the build sandbox has.
  root = "/tmp/factory-wipe-check";
  sandboxed = evaluate {
    unit = "wipe-check";
    persist = root;
    keep = [ "lib/models/weights" ];
    empty = [ "${root}/home/data" ];
    remove = [ "${root}/.fscrypt" ];
    history.repositories = [ "${root}/etc/nixos" ];
    fillFreeSpace = false;
  };
  script = sandboxed.systemd.services.wipe-check.serviceConfig.ExecStart;

  check =
    name: assertions:
    assert lib.all lib.id assertions;
    pkgs.runCommand "factory-wipe-${name}" { } "touch $out";
in
{
  factory-wipe-unit = check "unit" [
    (assertMsg (lib.elem "sysinit.target" unit.wantedBy) "the wipe does not run at boot")
    (assertMsg (lib.elem "sysinit.target" unit.before) "the wipe runs after sysinit")
    (assertMsg (lib.elem "systemd-tmpfiles-setup.service" unit.before) "the wipe runs after tmpfiles")
    (assertMsg (!unit.unitConfig.DefaultDependencies) "the wipe waits for basic.target")
    (assertMsg (
      unit.unitConfig.ConditionPathExists == "/persist/.losos-factory-wipe"
    ) "the marker moved")
    (assertMsg (
      unit.unitConfig.RequiresMountsFor == [ "/persist" ]
    ) "the wipe does not wait for the volume")
    (assertMsg (
      !(evaluate { enable = false; }).systemd.services ? losos-factory-wipe
    ) "a disabled wipe has a unit")
  ];

  factory-wipe-sweep =
    pkgs.runCommand "factory-wipe-sweep"
      {
        nativeBuildInputs = [ pkgs.git ];
      }
      ''
        r=${root}
        rm -rf "$r"
        mkdir -p "$r"/var/lib/{nixos,userborn,app,models/weights,models/key} "$r"/var/cache \
          "$r"/home/data/a "$r"/.fscrypt "$r"/etc/nixos
        touch "$r"/var/lib/nixos/uid-map "$r"/var/lib/app/db "$r"/var/lib/models/weights/w \
          "$r"/var/lib/models/key/k "$r"/var/.hidden "$r"/home/data/a/f "$r"/etc/nixos/flake.nix
        chmod 0700 "$r"/home/data
        (cd "$r"/etc/nixos && git init -q && git add -A \
          && git -c user.name=a -c user.email=a@b commit -qm one && touch two && git add two \
          && git -c user.name=a -c user.email=a@b commit -qm two)
        touch "$r"/.losos-factory-wipe
        ${script}

        test -e "$r"/var/lib/nixos/uid-map
        test -d "$r"/var/lib/userborn
        test -e "$r"/var/lib/models/weights/w
        test ! -e "$r"/var/lib/models/key
        test ! -e "$r"/var/lib/app
        test ! -e "$r"/var/cache
        test ! -e "$r"/var/.hidden
        test -d "$r"/home/data && test -z "$(ls -A "$r"/home/data)"
        test "$(stat -c %a "$r"/home/data)" = 700
        test ! -e "$r"/.fscrypt
        test "$(git -C "$r"/etc/nixos rev-list --count HEAD)" = 1
        test -e "$r"/etc/nixos/two
        test ! -e "$r"/.losos-factory-wipe
        rm -rf "$r"
        touch $out
      '';
}
