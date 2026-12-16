# The counter. GRUB's environment block (grubenv) holds the state:
#
#   losos_trial     the generation being tried (its store path's name)
#   losos_tries     starts it has left
#   losos_fallback  the menu entry of the last good generation, as "1>2"
#   losos_good      the last generation that passed the health gate
#   losos_failed    a generation that ran out of tries
#
# Each install arms the counter for the new default entry (arm.sh), and the
# lines below, run by GRUB before its menu, spend a try or fall back.
{
  config,
  lib,
  pkgs,
  ...
}:

let
  cfg = config.losos.common.bootAssessment;
  grub = config.boot.loader.grub;
  programs = import ./programs.nix { inherit pkgs; };
  paths = map (boot: boot.path) grub.mirroredBoots;
  # Only a boot path that is a mount of its own is checked: a root file
  # system on LVM or LUKS reads as plain ext4 here, so it could not be
  # judged anyway.
  fileSystemOf = path: config.fileSystems.${path} or null;
  writable = [
    "vfat"
    "ext2"
    "ext3"
    "ext4"
  ];

  # GRUB's script has no arithmetic, so each count is a case of its own,
  # up to the largest the option allows.
  spend = lib.concatMapStrings (
    left:
    lib.concatStrings [
      "  elif [ \"\${losos_tries}\" = \"${toString left}\" ]; then\n"
      "    set losos_tries=${toString (left - 1)}\n"
      "    save_env losos_tries\n"
    ]
  ) (lib.range 1 9);
in
lib.mkIf cfg.enable {
  assertions = [
    {
      assertion = grub.enable;
      message = "losos.common.bootAssessment counts tries in GRUB: set boot.loader.grub.enable.";
    }
    {
      assertion = grub.default != "saved";
      message = "losos.common.bootAssessment chooses the entry itself: boot.loader.grub.default cannot be \"saved\".";
    }
  ]
  ++ map (path: {
    assertion =
      let
        fs = fileSystemOf path;
      in
      fs == null || lib.elem fs.fsType writable;
    message = "losos.common.bootAssessment: GRUB can write its environment block under ${path} only on ${lib.concatStringsSep ", " writable}.";
  }) paths;

  # Skipped for a one-time entry (grub-reboot), which NixOS's own lines
  # mark with boot_once.
  boot.loader.grub.extraConfig = ''
    if [ -z "''${boot_once}" -a -n "''${losos_tries}" ]; then
      if [ "''${losos_tries}" = "0" ]; then
        if [ "''${losos_failed}" != "''${losos_trial}" ]; then
          set losos_failed="''${losos_trial}"
          save_env losos_failed
        fi
        if [ -n "''${losos_fallback}" ]; then
          set default="''${losos_fallback}"
        fi
    ${spend}  fi
    fi
  '';

  # Runs after NixOS has written grub.cfg; $1 is the new default system.
  # grub.cfg is in place by then, so a failure here would not stop the new
  # entry from starting, only the switch from finishing.
  boot.loader.grub.extraInstallCommands = ''
    BOOT_TRIES=${toString cfg.tries} \
    BOOT_GRUBENV=${lib.escapeShellArg (toString (map (p: "${p}/grub/grubenv") paths))} \
    BOOT_GRUB_CFG=${lib.escapeShellArg "${builtins.head paths}/grub/grub.cfg"} \
      ${lib.getExe programs.arm} "$1" \
      || echo "Boot assessment: the counter could not be armed; the new entry is not counted." >&2
  '';
}
