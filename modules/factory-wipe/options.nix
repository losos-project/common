# The options of the boot-time wipe, under losos.common.factoryWipe.
{ config, lib, ... }:

let
  inherit (lib) mkOption mkEnableOption types;
  cfg = config.losos.common.factoryWipe;
in
{
  options.losos.common.factoryWipe = {
    enable = mkEnableOption ''
      the boot-time wipe: when the marker is on the persistent volume, a
      unit before sysinit.target deletes everything swept that is not
      kept, empties and removes the listed paths, and overwrites the free
      space'';

    unit = mkOption {
      type = types.str;
      default = "losos-factory-wipe";
      description = "The name of the wipe's service, without `.service`.";
    };

    persist = mkOption {
      type = types.str;
      default = "/persist";
      description = ''
        The persistent volume's mount point. The unit waits for it, and the
        free space overwritten is this filesystem's.
      '';
    };

    marker = mkOption {
      type = types.str;
      default = "${cfg.persist}/.losos-factory-wipe";
      defaultText = lib.literalExpression ''"''${persist}/.losos-factory-wipe"'';
      description = ''
        The file whose presence starts the wipe. Whatever starts a reset
        creates it and restarts; the wipe removes it last.
      '';
    };

    sweep = mkOption {
      type = types.str;
      default = "${cfg.persist}/var";
      defaultText = lib.literalExpression ''"''${persist}/var"'';
      description = ''
        The directory swept with the keep-list: every entry in it goes
        except {option}`keep` and the directories that lead to a kept path.
      '';
    };

    keep = mkOption {
      type = types.listOf types.str;
      default = [ ];
      example = [ "lib/ollama/models" ];
      description = ''
        Paths relative to {option}`sweep` that survive, with the
        directories that lead to them. Added to the ones every system
        needs: the accounts' ids (`lib/nixos`, `lib/userborn`), so files
        keep their owners, `empty`, which NixOS makes immutable, and the
        `run` and `lock` links activation made before the unit starts.
      '';
    };

    empty = mkOption {
      type = types.listOf types.str;
      default = [ ];
      example = [ "/persist/etc/credstore.encrypted" ];
      description = ''
        Directories emptied, not removed. A directory impermanence binds on
        its own must stay: a source deleted under a live bind mount leaves
        a mount nothing can create files in. Modes and owners stay too.
      '';
    };

    remove = mkOption {
      type = types.listOf types.str;
      default = [ ];
      example = [ "/persist/.fscrypt" ];
      description = "Other paths removed whole, such as fscrypt's protector metadata.";
    };

    history = {
      repositories = mkOption {
        type = types.listOf types.str;
        default = [ ];
        example = [ "/persist/etc/nixos" ];
        description = ''
          Git repositories whose history starts again: `.git` is removed and
          the tree as it stands becomes one commit. A configuration
          repository's history is the owner's settings commit by commit.
        '';
      };
      name = mkOption {
        type = types.str;
        default = "installer";
        description = "The committer's name of the new first commit.";
      };
      email = mkOption {
        type = types.str;
        default = "installer@localhost";
        description = "The committer's address of the new first commit.";
      };
      message = mkOption {
        type = types.str;
        default = "install";
        description = "The message of the new first commit.";
      };
    };

    fillFreeSpace = mkOption {
      type = types.bool;
      default = true;
      description = ''
        Whether the free space of {option}`persist` is overwritten once
        after the deletions. `rm` leaves the blocks' contents, and a volume
        a TPM2 opens without PCRs could be read back from another boot
        medium. Turn it off only where that cannot happen.
      '';
    };
  };
}
