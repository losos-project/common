# The options of updates from a flake, under losos.common.updates.
{ lib, ... }:

let
  inherit (lib) mkOption mkEnableOption types;
in
{
  options.losos.common.updates = {
    enable = mkEnableOption ''
      updates from a flake: a scheduled nixos-rebuild, garbage collection
      of old generations, and a cap on the generations in the boot menu'';

    flake = mkOption {
      type = types.strMatching ".+#.+";
      example = "git+file:///etc/nixos#install";
      description = ''
        The flake and the configuration in it to rebuild from, as
        `<flake>#<name>`. The name is required: without it nixos-rebuild
        looks for `nixosConfigurations.<hostname>`, which a flake shared
        by many machines does not have.
      '';
    };

    impure = mkOption {
      type = types.bool;
      default = true;
      description = ''
        Whether the rebuild evaluates with `--impure`, so the flake can read
        files that belong to this machine alone (its drives, firmware and
        unlock mode, local settings) from outside the flake's tree. A pure
        evaluation of a published flake cannot see them and rebuilds the
        machine with the published defaults.
      '';
    };

    dates = mkOption {
      type = types.str;
      default = "03:00";
      description = "When the rebuild runs, as a systemd calendar event.";
    };

    randomizedDelaySec = mkOption {
      type = types.str;
      default = "30m";
      description = "A random delay added to {option}`dates`, so many machines do not fetch at once.";
    };

    allowReboot = mkOption {
      type = types.bool;
      default = false;
      description = ''
        Whether the machine reboots after a rebuild that changed the
        kernel, the initrd or the kernel modules. Off, the new kernel
        starts at the next reboot the person makes.
      '';
    };

    gc = {
      enable = mkOption {
        type = types.bool;
        default = true;
        description = ''
          Whether old generations are deleted on a schedule. A system that
          updates itself and is never cleaned by hand fills its store and
          its ESP otherwise.
        '';
      };
      dates = mkOption {
        type = types.str;
        default = "04:30";
        description = "When the collector runs. After the rebuild, so it does not race it.";
      };
      olderThan = mkOption {
        type = types.str;
        default = "14d";
        description = "Generations older than this are deleted (`--delete-older-than`).";
      };
    };

    generations = mkOption {
      type = types.ints.between 1 20;
      default = 5;
      description = ''
        How many generations the boot menu offers, in GRUB and in
        systemd-boot alike. Each one keeps a kernel and an initrd on the
        ESP, and the menu cap is what frees the ESP: an entry goes only
        when its generation is no longer listed.
      '';
    };
  };
}
