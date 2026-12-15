# The options of boot assessment, under losos.common.bootAssessment.
{ lib, ... }:

let
  inherit (lib) mkOption mkEnableOption types;
in
{
  options.losos.common.bootAssessment = {
    enable = mkEnableOption ''
      boot assessment in GRUB: a new generation gets a number of tries,
      GRUB spends one before each start, and once none is left it starts
      the last generation that passed the health gate. Needs GRUB, and its
      environment block (`grub/grubenv` under each boot path) on a file
      system GRUB can write: FAT or ext2/3/4 on a plain partition, not on
      LUKS, LVM, RAID, btrfs or ZFS'';

    tries = mkOption {
      type = types.ints.between 1 9;
      default = 3;
      description = ''
        Starts a new generation gets before GRUB falls back. A start that
        never reaches the health gate (a kernel panic, a hung initrd, a
        power cut) spends a try as well. Takes effect for the next
        generation installed.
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
          Units that must be active, together with multi-user.target, for
          a boot to pass. Each one is pulled in. A oneshot unit needs
          RemainAfterExit to stay active. When the gate passes, the booted
          generation is recorded as known good. When it fails on a
          generation still being tried, the machine reboots to spend the
          next try, or to fall back.
        '';
      };

      timeout = mkOption {
        type = types.ints.positive;
        default = 600;
        description = ''
          Seconds from the start of userspace the gate waits for its units
          and multi-user.target. The gate fails when they run out, or
          sooner if a unit fails.
        '';
      };
    };

    panicReboot = mkOption {
      type = types.nullOr types.ints.positive;
      default = 10;
      description = ''
        Seconds after a kernel panic before the machine reboots (`panic=`),
        so the start ends and its try is spent, instead of halting until
        someone turns the machine off. `null` leaves the kernel's default.
      '';
    };

    initrdTimeout = mkOption {
      type = types.nullOr types.ints.positive;
      default = 600;
      description = ''
        Seconds the initrd may run before it reboots, so an initrd that
        hangs (waiting for a device that never comes, or in its emergency
        mode) ends and spends its try. Time a passphrase or PIN prompt is
        open does not count. `null` turns the watchdog off.
      '';
    };
  };
}
