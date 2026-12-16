# The shell hooks of the backup scripts, under losos.common.backup.hooks.
# Each is the body of a shell function the scripts call; empty does
# nothing. `$dir` is the work directory in every hook.
{ lib, ... }:

let
  inherit (lib) mkOption types;
  hook =
    description:
    mkOption {
      type = types.lines;
      default = "";
      inherit description;
    };
in
{
  options.losos.common.backup.hooks = {
    preamble = hook ''
      Shell put before everything, in both scripts: functions the other
      hooks share.
    '';
    credential = hook ''
      Run once the credential's variables are exported, before restic: may
      export more of restic's, such as a REST server's password made from
      the password file.
    '';
    prepare = hook ''
      Backup: fill the staging folder `$stage` (copied with the paths),
      such as with SQLite's own consistent copy of a live database.
    '';
    open = hook ''
      Backup and restore: open what must be open to be read, such as an
      encrypted folder; may append more directories to the `paths` array.
    '';
    close = hook ''
      Backup and restore: close what `open` opened. Runs on every exit.
    '';
    stopped = hook ''
      Restore: after the units in `restore.stopUnits` are stopped, such as
      stopping containers their runtime keeps.
    '';
    putBack = hook ''
      Restore: after the paths are back. `$out` is the restored tree and
      `$staged` the staging folder inside it.
    '';
  };

  options.losos.common.backup.restore.stopUnits = mkOption {
    type = types.listOf types.str;
    default = [ ];
    example = [ "app.service" ];
    description = ''
      Units stopped, if active, before anything is put back, and started
      again at the end whatever happened.
    '';
  };
}
