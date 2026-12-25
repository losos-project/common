# The options of system administration without root, under
# losos.common.systemControl.
{ lib, pkgs, ... }:

let
  inherit (lib) mkOption mkEnableOption types;

  # A name with its suffix. systemctl adds a missing one, and polkit would
  # then compare a name nothing has.
  unitName = types.strMatching ".+\\.[a-z]+";
in
{
  options.losos.common.systemControl = {
    enable = mkEnableOption ''
      the system service: a daemon, running as its own account, that starts,
      stops, restarts and reloads units and installs updates when polkit
      says the caller may, and `losos-system`, the command that asks it'';

    package = mkOption {
      type = types.package;
      default = pkgs.callPackage ../../nix/system.nix { };
      defaultText = lib.literalMD "the `losos-system` crate of this repository";
      description = "The package with the daemon, the command and their data files.";
    };

    update = {
      install = mkOption {
        type = types.str;
        default = "systemd-sysupdate.service";
        description = ''
          The unit `losos-system update` starts. It installs the newest
          version. Desktop updates with systemd-sysupdate; a system that
          rebuilds itself names the unit that does it.

          It has to be a unit whose start ends when the update has ended,
          and fails when the update failed: `Type=oneshot`. With any other
          type the command returns, and `--reboot` starts the unit below,
          while the update still runs. systemd ships
          `systemd-sysupdate-update.service`, which the default is another
          name for, as `Type=simple`, so a system that keeps the default
          sets the type itself.
        '';
      };

      reboot = mkOption {
        type = types.str;
        default = "systemd-sysupdate-reboot.service";
        description = ''
          The unit `losos-system update --reboot` starts afterwards. It
          reboots into what the first one installed, and must do nothing
          when nothing was installed.
        '';
      };
    };

    exclusive = mkOption {
      type = types.bool;
      default = false;
      description = ''
        Whether this is the only way to manage units. polkit then refuses
        everyone but the service's account, so that `systemctl restart`
        and `run0` cannot reach root past it; root itself is never asked.
      '';
    };

    neverStart = mkOption {
      type = types.listOf unitName;
      default = [
        "debug-shell.service"
        "emergency.service"
        "emergency.target"
        "rescue.service"
        "rescue.target"
      ];
      description = ''
        Units the service never starts without being asked by the kernel's
        command line. `debug-shell.service` is a root shell with no
        password, and the emergency and rescue shells are root shells for
        whoever knows root's: starting one would make managing a unit a way
        to root. polkit is asked only about the unit named, not about what
        that one pulls in, so the targets that start a shell are listed as
        well. A definition replaces this list; repeat it to add to it.

        Each is the unit's own full name, such as `name@instance.service`:
        an alias or a bare template matches nothing.
      '';
    };

    neverStop = mkOption {
      type = types.listOf unitName;
      default = [ ];
      example = [ "kill-switch.service" ];
      description = ''
        Units the service never stops or restarts, for a protection that
        has a switch of its own and would otherwise go away unnoticed.
        Starting and reloading them stays allowed, and a unit that runs as
        root, such as that switch, may still stop them. Only the unit named
        is checked, by its own full name. Stopping or starting another one
        can still take a unit here along (`Requires=`, `BindsTo=`,
        `PartOf=`, `Conflicts=`), so what it protects has to hold while the
        unit is stopped.
      '';
    };
  };
}
