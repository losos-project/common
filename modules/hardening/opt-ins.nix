# The opt-ins that can break something, each on its own switch (options.nix).
{
  config,
  lib,
  pkgs,
  ...
}:

let
  cfg = config.losos.common.hardening;
in
{
  config = lib.mkMerge [
    (lib.mkIf cfg.apparmor.enable {
      security.apparmor = {
        enable = true;
        packages = [ pkgs.apparmor-profiles ];
        # killUnconfinedConfinables stays at its default: killing the wrong
        # daemon on a machine nobody is watching costs a reinstall.
      };
    })

    (lib.mkIf cfg.nosmt.enable {
      security.allowSimultaneousMultithreading = false;
    })

    (lib.mkIf cfg.usbguard.enable {
      services.usbguard = {
        enable = true;
        implicitPolicyTarget = "block";
        presentDevicePolicy = "keep";
      };
    })
  ];
}
