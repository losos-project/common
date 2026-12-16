# The options of the backup scripts, under losos.common.backup: what is
# copied, where to and how much is kept. The shell hooks are in
# options-hooks.nix.
{ lib, ... }:

let
  inherit (lib) mkOption mkEnableOption types;
in
{
  options.losos.common.backup = {
    enable = mkEnableOption ''
      the backup and restore scripts: restic to the bucket a credential
      names, with what the system copies and puts back'';

    prefix = mkOption {
      type = types.str;
      default = "losos";
      description = "The scripts are `<prefix>-backup` and `<prefix>-restore`.";
    };

    workDir = mkOption {
      type = types.str;
      default = "/var/lib/losos-backup";
      description = ''
        The scripts' own directory, made 0700: restic's cache, `last.json`
        (crates/backup's Report) and the staging folders. A staging copy
        holds database dumps and never outlives a run.
      '';
    };

    credential = mkOption {
      type = types.str;
      default = "backup-bucket";
      description = ''
        The credential the job is given (`LoadCredentialEncrypted=`) with
        the bucket's settings, read from `$CREDENTIALS_DIRECTORY`.
      '';
    };

    variables = mkOption {
      type = types.listOf (types.strMatching "[A-Z_][A-Z0-9_]*");
      default = [ ];
      example = [ "LOSOS_DOOR_ORDER" ];
      description = ''
        Names the credential may set besides the bucket's own
        (`RESTIC_REPOSITORY`, `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`,
        `AWS_DEFAULT_REGION`, `LOSOS_S3_STORAGE_CLASS`, `LOSOS_S3_THAW`). A
        line with any other name is ignored.
      '';
    };

    tag = mkOption {
      type = types.str;
      default = "losos";
      description = "The restic tag on every snapshot; restores and tidying look only at it.";
    };

    keepLast = mkOption {
      type = types.ints.positive;
      default = 7;
      description = ''
        Snapshots kept after a backup. In a class that needs a thaw, only
        packs nothing uses are deleted, never repacked.
      '';
    };

    paths = mkOption {
      type = types.listOf types.str;
      default = [ ];
      example = [ "/var/lib/app" ];
      description = ''
        Absolute directories copied as they are, those that exist. A
        restore puts each back with rsync, deleting what the backup did
        not have.
      '';
    };

    exclude = mkOption {
      type = types.listOf types.str;
      default = [ ];
      example = [ "/var/lib/app/db.sqlite-wal" ];
      description = "restic `--exclude` patterns, such as a live database copied by a hook instead.";
    };

    extraPackages = mkOption {
      type = types.listOf types.package;
      default = [ ];
      description = "Programs the hooks call, such as sqlite.";
    };

    scripts = {
      backup = mkOption {
        type = types.package;
        readOnly = true;
        description = "The backup script, for the system to run as a job.";
      };
      restore = mkOption {
        type = types.package;
        readOnly = true;
        description = "The restore script, for the system to run as a job.";
      };
    };
  };
}
