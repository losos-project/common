# A stateless root, under losos.common.impermanence: `/` is a tmpfs, the
# persistent volume is mounted from the initrd, and only the directories
# and files listed come back from it, through nix-community's impermanence
# (imported beside this module by the flake output).
#
# What is listed is each system's own: each keeps the Nix store and what
# its services write. The tmpfs is declared by whoever lays out the disk
# (losos.common.disko's `tmpfsRoot`).
{
  config,
  lib,
  ...
}:

let
  cfg = config.losos.common.impermanence;
  declared = config.environment.persistence ? ${cfg.path};
in
{
  key = "losos-common-impermanence";
  _file = ./default.nix;
  imports = [
    ./options.nix
    ./sources.nix
  ];

  config = lib.mkIf cfg.enable {
    environment.persistence.${cfg.path} = {
      inherit (cfg) hideMounts directories files;
    };

    # The bind mounts of /var and the rest are made from the initrd.
    fileSystems = lib.mkIf declared { ${cfg.path}.neededForBoot = true; };

    assertions = [
      {
        # Lets a check pick this assertion out without forcing the others.
        from = "losos.common.impermanence";
        assertion = cfg.tmpfsRoot && declared -> (config.fileSystems."/".fsType or null) == "tmpfs";
        message = "losos.common.impermanence: / is not a tmpfs, so state would outlive a reboot unlisted.";
      }
    ];
  };
}
