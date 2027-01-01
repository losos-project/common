# Eval-only checks for system-control: a minimal NixOS system with the
# module on, and assertions on the account, the unit and the polkit rules.
{
  pkgs,
  self,
  nixpkgs,
}:

let
  inherit (nixpkgs) lib;
  inherit (lib) assertMsg hasInfix;

  evaluate =
    extra:
    (lib.nixosSystem {
      modules = [
        self.nixosModules.system-control
        {
          nixpkgs.hostPlatform = pkgs.stdenv.hostPlatform.system;
          boot.loader.grub.enable = false;
          fileSystems."/" = {
            device = "none";
            fsType = "tmpfs";
          };
          system.stateVersion = "26.11";
          losos.common.systemControl.enable = true;
        }
        extra
      ];
    }).config;

  plain = builtins.unsafeDiscardStringContext;
  rules = c: c.security.polkit.extraConfig;
  exec = c: plain c.systemd.services.losos-system.serviceConfig.ExecStart;

  defaults = evaluate { };
  exclusive = evaluate { losos.common.systemControl.exclusive = true; };
  rebuilding = evaluate {
    losos.common.systemControl.update = {
      install = "losos-rebuild.service";
      reboot = "losos-reboot.service";
    };
  };
  protecting = evaluate { losos.common.systemControl.neverStop = [ "kill-switch.service" ]; };
  off = evaluate { losos.common.systemControl.enable = lib.mkForce false; };

  # A VM test needs KVM, so it is not in `nix flake check`:
  #   nix build .#checks.x86_64-linux.system-control-defaults.vm
  vm = pkgs.testers.runNixOSTest (import ./vm-test.nix { inherit self; });

  # The rules themselves, run by the engine polkit runs them with.
  decisions = pkgs.runCommand "system-control-decisions" { nativeBuildInputs = [ pkgs.duktape ]; } ''
    # The rule knows a transient unit by this message.
    grep -F "Authentication is required to start transient unit" \
      ${pkgs.systemd.src}/src/core/dbus-manager.c
    cat ${./decisions.js} ${pkgs.writeText "rules.js" (rules protecting)} > all.js
    echo 'decide();' >> all.js
    duk all.js
    touch $out
  '';

  check =
    name: assertions:
    assert lib.all lib.id assertions;
    pkgs.runCommand "system-control-${name}" {
      passthru = lib.optionalAttrs (name == "defaults") { inherit vm; };
    } "touch $out";
in
{
  system-control-decisions = decisions;

  system-control-defaults = check "defaults" [
    (assertMsg defaults.users.users.losos-system.isSystemUser "the account is not a system user")
    (assertMsg (
      defaults.systemd.services.losos-system.serviceConfig.BusName == "org.losos1.System"
    ) "the unit does not own the bus name")
    (assertMsg (hasInfix "--install systemd-sysupdate.service" (exec defaults)) "sysupdate is not the default")
    (assertMsg (lib.all (unit: hasInfix ''"${unit}"'' (rules defaults)) [
      "debug-shell.service"
      "emergency.service"
      "emergency.target"
      "rescue.service"
      "rescue.target"
    ]) "a root shell can be started")
    (assertMsg (!(hasInfix "polkit.Result.NO;" (rules defaults))) "units are exclusive by default")
    (assertMsg (builtins.elem defaults.systemd.services.losos-system.serviceConfig.User [
      "losos-system"
    ]) "wrong user")
  ];

  system-control-exclusive = check "exclusive" [
    (assertMsg (hasInfix "polkit.Result.NO;" (rules exclusive)) "nobody else is refused")
    (assertMsg (hasInfix ''subject.user !== "losos-system"'' (rules exclusive)) "the account is refused too")
  ];

  system-control-never-stop = check "never-stop" [
    (assertMsg (hasInfix "var neverStop = [];" (rules defaults)) "a unit cannot be stopped by default")
    (assertMsg (hasInfix ''var neverStop = ["kill-switch.service"];'' (rules protecting)) "neverStop is not in the rule")
    (assertMsg (
      !(builtins.tryEval (
        rules (evaluate {
          losos.common.systemControl.neverStop = [ "kill-switch" ];
        })
      )).success
    ) "a name without its suffix is taken")
  ];

  system-control-update-units = check "update-units" [
    (assertMsg (hasInfix "--install losos-rebuild.service" (exec rebuilding)) "the install unit is ignored")
    (assertMsg (hasInfix "--reboot losos-reboot.service" (exec rebuilding)) "the reboot unit is ignored")
  ];

  system-control-off = check "off" [
    (assertMsg (!(off.users.users ? losos-system)) "the account exists while off")
    (assertMsg (!(off.systemd.services ? losos-system)) "the unit exists while off")
  ];
}
