# The options of log limits, under losos.common.logCaps.
{ lib, ... }:

let
  inherit (lib) mkOption mkEnableOption types;

  file = types.submodule {
    options = {
      path = mkOption {
        type = types.str;
        example = "/var/lib/example/audit.log";
        description = "The file, or a glob of files, the rule rotates.";
      };
      size = mkOption {
        type = types.str;
        default = "10M";
        description = "Rotated once it is larger than this, as logrotate sizes (`100k`, `10M`).";
      };
      rotate = mkOption {
        type = types.ints.unsigned;
        default = 3;
        description = "How many rotated files are kept.";
      };
      compress = mkOption {
        type = types.bool;
        default = true;
        description = "Whether rotated files are compressed.";
      };
      copytruncate = mkOption {
        type = types.bool;
        default = false;
        description = ''
          Whether the file is copied and truncated in place rather than
          renamed. Set it for a file a writer holds open in append mode
          (a long job's output); leave it off for one the writer opens per
          line and creates again when missing, so no line is lost.
        '';
      };
    };
  };
in
{
  options.losos.common.logCaps = {
    enable = mkEnableOption ''
      limits on every log the system writes: the journal, the kubelet's
      pod logs, nginx's, the files in {option}`losos.common.logCaps.files`
      and Nix's build logs'';

    journal = {
      maxUse = mkOption {
        type = types.strMatching "[1-9][0-9]*[KMG]";
        default = "512M";
        example = "1G";
        description = ''
          The most disk space the system journal may take, as a number with
          K, M or G after it. journald's own default is a tenth of the file
          system, up to 4 GiB.
        '';
      };
      maxRetention = mkOption {
        type = types.str;
        default = "1month";
        description = "Entries older than this are deleted (`MaxRetentionSec`).";
      };
    };

    podLogs = {
      enable = mkOption {
        type = types.bool;
        default = true;
        description = ''
          Whether the kubelets of k3s and rke2 rotate each container's log
          at {option}`maxSize`, keeping {option}`maxFiles`. It only adds a
          KubeletConfiguration, so it costs nothing where neither runs.
        '';
      };
      maxSize = mkOption {
        type = types.str;
        default = "10Mi";
        description = "A container's log is rotated at this size (the kubelet's own default is 10Mi).";
      };
      maxFiles = mkOption {
        type = types.ints.between 2 100;
        default = 3;
        description = "How many files a container's log keeps (the kubelet's own default is 5).";
      };
    };

    nginx = {
      enable = mkOption {
        type = types.bool;
        default = true;
        description = ''
          Whether nixpkgs' weekly logrotate rule for nginx also rotates at
          {option}`maxSize`, for a busy week. Only while nginx is on.
        '';
      };
      maxSize = mkOption {
        type = types.str;
        default = "20M";
        description = "nginx's logs are rotated before the week is out once they pass this.";
      };
      rotate = mkOption {
        type = types.ints.unsigned;
        default = 8;
        description = "How many rotated nginx logs are kept.";
      };
    };

    files = mkOption {
      type = types.attrsOf file;
      default = { };
      example = {
        example-audit.path = "/var/lib/example/audit.log";
      };
      description = ''
        The system's own append-only log files, by logrotate rule name. A
        service that writes a file of its own and does not rotate it gets a
        rule here.
      '';
    };

    nixBuildLogAge = mkOption {
      type = types.nullOr types.str;
      default = "30d";
      description = ''
        Nix keeps a compressed log of every derivation built on the machine
        under `/nix/var/log/nix/drvs`, and the garbage collector leaves
        them. Older ones are deleted at this age (a systemd-tmpfiles age).
        Null leaves them alone: right on a machine with no Nix of its own,
        such as an image updated by systemd-sysupdate.
      '';
    };
  };
}
