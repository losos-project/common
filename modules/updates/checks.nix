# Eval-only checks of updates from a flake: the rebuild carries the
# configuration's name and --impure, the collector and the menu cap are
# set, and a flake without a configuration name is refused.
{
  pkgs,
  self,
  nixpkgs,
}:

let
  inherit (nixpkgs) lib;
  inherit (lib) assertMsg;

  evaluate =
    settings:
    (lib.nixosSystem {
      modules = [
        self.nixosModules.updates
        {
          nixpkgs.hostPlatform = pkgs.stdenv.hostPlatform.system;
          boot.loader.grub.enable = false;
          fileSystems."/".device = "none";
          system.stateVersion = "26.11";
          losos.common.updates = settings // {
            enable = true;
          };
        }
      ];
    }).config;

  appliance = evaluate {
    flake = "git+file:///etc/nixos#install";
    allowReboot = true;
  };
  pure = evaluate {
    flake = "github:example/system#desktop";
    impure = false;
    generations = 3;
  };
  # The type refuses a flake with no `#name`; tryEval sees the throw.
  unnamed = builtins.tryEval (evaluate { flake = "git+file:///etc/nixos"; }).system.autoUpgrade.flake;

  upgrade = appliance.system.autoUpgrade;

  check =
    name: assertions:
    assert lib.all lib.id assertions;
    pkgs.runCommand "updates-${name}" { } "touch $out";
in
{
  updates-rebuild = check "rebuild" [
    (assertMsg upgrade.enable "the rebuild is off")
    (assertMsg (upgrade.flake == "git+file:///etc/nixos#install") "the flake is not passed on")
    (assertMsg (lib.elem "--impure" upgrade.flags) "the rebuild is not impure")
    (assertMsg upgrade.allowReboot "allowReboot is lost")
    (assertMsg (upgrade.dates == "03:00") "the default schedule changed")
    (assertMsg appliance.nix.gc.automatic "the collector is off")
    (assertMsg (
      appliance.nix.gc.options == "--delete-older-than 14d"
    ) "the collector keeps every generation")
    (assertMsg (appliance.boot.loader.grub.configurationLimit == 5) "GRUB's menu is not capped")
    (assertMsg (
      appliance.boot.loader.systemd-boot.configurationLimit == 5
    ) "systemd-boot's menu is not capped")
    (assertMsg (!(lib.elem "--impure" pure.system.autoUpgrade.flags)) "a pure rebuild passes --impure")
    (assertMsg (pure.boot.loader.grub.configurationLimit == 3) "the cap is not passed on")
    (assertMsg (!pure.system.autoUpgrade.allowReboot) "the machine reboots by default")
    (assertMsg (!unnamed.success) "a flake without a configuration name is accepted")
  ];
}
