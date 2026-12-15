# The options of boot assessment, under losos.common.bootAssessment.
{ lib, ... }:

let
  inherit (lib) mkOption mkEnableOption types;
in
{
  options.losos.common.bootAssessment = {
    enable = mkEnableOption ''
      boot assessment: a newly installed boot entry gets a number of tries,
      each start spends one before userspace runs, and the entry is marked
      good only once the health gate has passed and boot-complete.target is
      reached. An entry that runs out of tries goes behind the older one'';

    loader = mkOption {
      type = types.enum [
        "systemd-boot"
        "limine"
        "none"
      ];
      description = ''
        Which boot loader starts the system, and so who spends the tries.

        - `systemd-boot`: the loader counts by itself before it starts an
          entry (nixpkgs' `boot.loader.systemd-boot.bootCounting`), and
          `systemd-bless-boot.service` marks the entry good.
        - `limine`: Limine cannot rename a file, so a unit in the initrd
          renames the started UKI to spend one try and changes limine.conf
          to match; `losos-boot-bless.service` marks it good from userspace
          and runs {option}`losos.common.bootAssessment.limine.menuCommand`.
        - `none`: nothing counts tries, for a loader with no counter such as
          GRUB on a legacy BIOS. The health gate, the initrd watchdog and the
          panic reboot still apply, but a reboot starts the same entry again.
      '';
    };

    tries = mkOption {
      type = types.ints.between 1 9;
      default = 3;
      description = ''
        Starts a new entry gets before it counts as bad. With `systemd-boot`
        this is handed to nixpkgs' boot counting. With `limine` the program
        that installs a UKI writes the count into its file name, and should
        read it from here.
      '';
    };

    healthGate = {
      units = mkOption {
        type = types.listOf types.str;
        default = [ ];
        example = [
          "nginx.service"
          "display-manager.service"
        ];
        description = ''
          Units that must be active before boot-complete.target, and so
          before an entry is marked good. Each one is pulled in and waited
          for. A oneshot unit needs RemainAfterExit to stay active.
        '';
      };

      timeout = mkOption {
        type = types.ints.positive;
        default = 600;
        description = ''
          Seconds the gate waits for its units to become active. When they
          run out, or a unit fails first, the gate fails and the entry is
          not marked good.
        '';
      };

      noFailedUnits = mkOption {
        type = types.bool;
        default = false;
        description = ''
          Also require that no unit at all has failed
          (`systemd-boot-check-no-failures.service`). Strict: on a system
          where some unit fails as a matter of course, every new entry
          would be judged bad.
        '';
      };

      rebootOnFailure = mkOption {
        type = types.bool;
        default = false;
        description = ''
          Reboot when the gate fails on a boot that is still being assessed
          and has tries left, so the next try, or the older entry, comes at
          once rather than at the next reboot someone makes. Never on a boot
          of an entry already marked good, or one on its last try, so it
          cannot loop. Suits a machine nobody sits at; on a desktop it would
          restart under its user.
        '';
      };
    };

    initrdTimeout = mkOption {
      type = types.nullOr types.ints.positive;
      default = 600;
      description = ''
        Seconds the initrd may run before it reboots, so an initrd that hangs
        (waiting for a device that never comes, or in its emergency mode)
        spends its try and the next start can fall back. Time a passphrase
        or PIN prompt is open does not count. `null` turns it off.
      '';
    };

    panicReboot = mkOption {
      type = types.nullOr types.ints.positive;
      default = 10;
      description = ''
        Seconds after a kernel panic before the machine reboots (`panic=`),
        instead of halting until someone turns it off. `null` leaves the
        kernel's default.
      '';
    };

    limine = {
      entryName = mkOption {
        type = types.nullOr types.str;
        default = null;
        example = "losos-desktop_1.2";
        description = ''
          The file name of this system's UKI in EFI/Linux, without the try
          counter and `.efi`. The counter and the bless look for
          `<entryName>+<left>[-<done>].efi`. Required with `limine`.
        '';
      };

      menuCommand = mkOption {
        type = types.nullOr types.str;
        default = null;
        description = ''
          Program that writes Limine's menu again from the UKIs, run as
          `<command> --esp <directory>` after the bless renames a UKI. The
          initrd does not run it: it changes the file names in limine.conf
          itself and puts an entry with no try left behind the others.
        '';
      };

      partitionParameter = mkOption {
        type = types.nullOr types.str;
        default = null;
        example = "losos.esp";
        description = ''
          A kernel command line parameter that names, by partition UUID, the
          partition the boot started from. Used where the firmware has no
          EFI variables to say so (a legacy BIOS). Without it, and without
          those variables, every ESP and XBOOTLDR partition is searched.
        '';
      };
    };
  };
}
