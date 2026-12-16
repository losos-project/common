# The two scripts: the options become shell variables and the hooks
# shell functions, ahead of backup.sh or restore.sh, which share
# credential.sh.
{
  config,
  lib,
  pkgs,
  ...
}:

let
  cfg = config.losos.common.backup;
  args = lib.escapeShellArgs;
  known = [
    "RESTIC_REPOSITORY"
    "AWS_ACCESS_KEY_ID"
    "AWS_SECRET_ACCESS_KEY"
    "AWS_DEFAULT_REGION"
    "LOSOS_S3_STORAGE_CLASS"
    "LOSOS_S3_THAW"
  ];
  fn = name: body: ''
    ${name}() {
      :
      ${body}
    }
  '';
  head = ''
    dir=${lib.escapeShellArg cfg.workDir}
    credential=${lib.escapeShellArg cfg.credential}
    variables=(${args (known ++ cfg.variables)})
    tag=${lib.escapeShellArg cfg.tag}
    keep_last=${toString cfg.keepLast}
    copy_paths=(${args cfg.paths})
    excludes=(${args cfg.exclude})
    stop_units=(${args cfg.restore.stopUnits})
    ${cfg.hooks.preamble}
    ${fn "on_credential" cfg.hooks.credential}
    ${fn "on_open" cfg.hooks.open}
    ${fn "on_close" cfg.hooks.close}
  '';
  # Each script defines only its own hooks, so shellcheck sees a hook's
  # variables where they are set.
  hooks = {
    backup = fn "on_prepare" cfg.hooks.prepare;
    restore = fn "on_stopped" cfg.hooks.stopped + fn "on_put_back" cfg.hooks.putBack;
  };

  script =
    name: file:
    pkgs.writeShellApplication {
      name = "${cfg.prefix}-${name}";
      runtimeInputs = [
        pkgs.restic
        pkgs.coreutils
        pkgs.findutils
        pkgs.gnugrep
        pkgs.jq
        pkgs.rsync
        pkgs.systemd
        pkgs.util-linux
      ]
      ++ cfg.extraPackages;
      # Both scripts get every option's variable; each reads only its own.
      excludeShellChecks = [ "SC2034" ];
      text = head + hooks.${name} + builtins.readFile ./credential.sh + builtins.readFile file;
    };
in
{
  config = lib.mkIf cfg.enable {
    losos.common.backup.scripts = {
      backup = script "backup" ./backup.sh;
      restore = script "restore" ./restore.sh;
    };
    systemd.tmpfiles.rules = [ "d ${cfg.workDir} 0700 root root -" ];
  };
}
