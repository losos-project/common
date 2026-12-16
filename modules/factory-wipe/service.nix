# The wipe's unit, before sysinit.target and before tmpfiles, so every
# service later finds an empty directory and sets itself up as on its
# first boot. The script is wipe.sh with the options as shell variables.
{
  config,
  lib,
  pkgs,
  ...
}:

let
  cfg = config.losos.common.factoryWipe;

  # What every system keeps, under the swept directory.
  keep = lib.unique (
    [
      "lib/nixos"
      "lib/userborn"
      "empty"
      "run"
      "lock"
    ]
    ++ cfg.keep
  );
  # Every directory a kept path is inside of: walked into, never deleted.
  parentsOf =
    path:
    let
      parts = lib.splitString "/" path;
    in
    lib.genList (n: lib.concatStringsSep "/" (lib.take (n + 1) parts)) (builtins.length parts - 1);
  walk = lib.unique (lib.concatMap parentsOf keep);

  args = lib.escapeShellArgs;
  wipe = pkgs.writeShellApplication {
    name = cfg.unit;
    runtimeInputs = [
      pkgs.coreutils
      pkgs.findutils
      pkgs.git
      pkgs.util-linux
    ];
    text = ''
      persist=${lib.escapeShellArg cfg.persist}
      marker=${lib.escapeShellArg cfg.marker}
      sweep_root=${lib.escapeShellArg cfg.sweep}
      keep_paths=(${args keep})
      walk_paths=(${args walk})
      empty_dirs=(${args cfg.empty})
      remove_paths=(${args cfg.remove})
      repositories=(${args cfg.history.repositories})
      committer_name=${lib.escapeShellArg cfg.history.name}
      committer_email=${lib.escapeShellArg cfg.history.email}
      commit_message=${lib.escapeShellArg cfg.history.message}
      fill=${if cfg.fillFreeSpace then "1" else "0"}
    ''
    + builtins.readFile ./wipe.sh;
  };
in
{
  config = lib.mkIf cfg.enable {
    systemd.services.${cfg.unit} = {
      description = "Delete the owner's data after a factory reset";
      wantedBy = [ "sysinit.target" ];
      before = [
        "sysinit.target"
        "systemd-tmpfiles-setup.service"
        "systemd-journal-flush.service"
      ];
      after = [ "local-fs.target" ];
      unitConfig = {
        DefaultDependencies = false;
        ConditionPathExists = cfg.marker;
        RequiresMountsFor = [ cfg.persist ];
      };
      serviceConfig = {
        Type = "oneshot";
        ExecStart = lib.getExe wipe;
      };
    };
  };
}
