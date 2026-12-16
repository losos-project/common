# Eval-only checks of impermanence: the list reaches environment.persistence,
# the volume is needed for boot, the sources are made by number before
# impermanence's own step, and a persistent root is refused.
{
  pkgs,
  self,
  nixpkgs,
}:

let
  inherit (nixpkgs) lib;
  inherit (lib) assertMsg;

  evaluate =
    extra:
    (lib.nixosSystem {
      modules = [
        self.nixosModules.disko
        self.nixosModules.impermanence
        {
          nixpkgs.hostPlatform = pkgs.stdenv.hostPlatform.system;
          boot.loader.grub.enable = false;
          system.stateVersion = "26.11";
          users.users.owner = {
            isNormalUser = true;
            uid = 1000;
            group = "owner";
            homeMode = "700";
          };
          users.groups.owner.gid = 1000;
          losos.common.disko = {
            enable = true;
            disks = [ "/dev/vda" ];
          };
          losos.common.impermanence = {
            enable = true;
            directories = [
              "/var/lib"
              {
                directory = "/home/owner/data";
                user = "owner";
                group = "owner";
                mode = "0700";
              }
            ];
            files = [ "/etc/machine-id" ];
          };
        }
        extra
      ];
    }).config;

  stateless = evaluate { };
  persistentRoot = evaluate {
    losos.common.disko.tmpfsRoot.enable = false;
    fileSystems."/" = {
      device = "/dev/vda2";
      fsType = "ext4";
    };
  };

  # Only ours, picked out by `from`: forcing every assertion of a bare
  # system reads options this nixpkgs removed.
  refused =
    c:
    lib.any (a: !a.assertion) (
      lib.filter (a: a.from or null == "losos.common.impermanence") c.assertions
    );
  persisted = stateless.environment.persistence."/persist";
  activation = stateless.system.activationScripts;
  sources = activation.persistentSourcesByNumber.text;

  check =
    name: assertions:
    assert lib.all lib.id assertions;
    pkgs.runCommand "impermanence-${name}" { } "touch $out";
in
{
  impermanence-stateless = check "stateless" [
    (assertMsg (stateless.fileSystems."/persist".neededForBoot) "/persist is not needed for boot")
    (assertMsg (lib.elem "/var/lib" (
      map (d: d.directory) persisted.directories
    )) "/var/lib is not persisted")
    (assertMsg (lib.elem "/etc/machine-id" (
      map (f: f.file) persisted.files
    )) "the machine ID is not persisted")
    (assertMsg persisted.hideMounts "the bind mounts are not hidden")
    (assertMsg (lib.elem "persistentSourcesByNumber" activation.createPersistentStorageDirs.deps) "impermanence's step does not wait for the sources")
    (assertMsg (lib.hasInfix "ensure /persist/home/owner 1000 1000 700" sources) "the home parent is not made as its owner")
    (assertMsg (lib.hasInfix "ensure /persist/home/owner/data 1000 1000 0700" sources) "the directory is not made by number")
    (assertMsg (lib.hasInfix "ensure /persist/home 0 0 0755" sources) "a plain parent is not root's")
    (assertMsg (!(refused stateless)) "a stateless root is refused")
    # The whole system evaluates, with impermanence's own module on this
    # nixpkgs (nix/impermanence.nix).
    (builtins.seq stateless.system.build.toplevel.drvPath true)
  ];

  impermanence-persistent-root = check "persistent-root" [
    (assertMsg (refused persistentRoot) "a persistent root is accepted")
  ];
}
