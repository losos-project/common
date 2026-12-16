# The options of impermanence, under losos.common.impermanence.
{ lib, ... }:

let
  inherit (lib) mkOption mkEnableOption types;
  entry = types.either types.str (types.attrsOf types.anything);
in
{
  options.losos.common.impermanence = {
    enable = mkEnableOption ''
      a stateless root: `/` is a tmpfs emptied at every boot, and only what
      is listed here comes back, bind-mounted from the persistent volume by
      nix-community's impermanence'';

    path = mkOption {
      type = types.str;
      default = "/persist";
      description = ''
        Where the persistent volume is mounted. It is marked
        `neededForBoot`, because the bind mounts of `/var` and the rest are
        made from the initrd, before the system is started.
      '';
    };

    hideMounts = mkOption {
      type = types.bool;
      default = true;
      description = "Whether the bind mounts are hidden from file managers' lists of volumes.";
    };

    directories = mkOption {
      type = types.listOf entry;
      default = [ ];
      example = [
        "/var/lib"
        {
          directory = "/etc/credstore.encrypted";
          mode = "0700";
        }
      ];
      description = ''
        Directories that outlive a reboot, as impermanence's
        `environment.persistence.<path>.directories` takes them: a path, or
        an attribute set with `directory` and optionally `user`, `group` and
        `mode`. Every user and group named must have a fixed uid or gid:
        the sources are created by number before impermanence runs (see
        {option}`createSourcesByNumber`).
      '';
    };

    files = mkOption {
      type = types.listOf entry;
      default = [ ];
      example = [ "/etc/machine-id" ];
      description = "Files that outlive a reboot, as impermanence's `files` takes them.";
    };

    createSourcesByNumber = mkOption {
      type = types.bool;
      default = true;
      description = ''
        Whether an activation step creates every persisted directory's
        source, and its parents, by numeric uid and gid before
        impermanence's own step. impermanence chowns a source it creates
        by name, which fails during an install's chroot activation when
        users are made at boot (userborn, systemd-sysusers) and there is
        no passwd file yet. A user's home among the parents is created
        with that user's owner and `homeMode`.
      '';
    };

    tmpfsRoot = mkOption {
      type = types.bool;
      default = true;
      description = ''
        Whether to require that `/` is a tmpfs. The tmpfs itself is
        declared by whoever lays out the disk (losos.common.disko's
        `tmpfsRoot`, or a `fileSystems."/"` of the system's own); this
        only refuses a configuration where it is not.
      '';
    };
  };
}
