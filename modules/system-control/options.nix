# The options of system administration without root, under
# losos.common.systemControl.
{ lib, pkgs, ... }:

let
  inherit (lib) mkOption mkEnableOption types;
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
      type = types.listOf types.str;
      default = [ "debug-shell.service" ];
      description = ''
        Units the service never starts without being asked by the kernel's
        command line. `debug-shell.service` is a root shell with no
        password: starting it would make managing a unit a way to root.
      '';
    };
  };
}
