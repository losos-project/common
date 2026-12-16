# Eval-only checks of updates from a flake: the rebuild carries the
# configuration's name and --impure, the collector and the menu cap are
# set on the loader in use, and a flake without a configuration name is
# refused.
{
  pkgs,
  self,
  nixpkgs,
}:

let
  inherit (nixpkgs) lib;
  inherit (lib) assertMsg;

  evaluate =
    loader: settings:
    (lib.nixosSystem {
      modules = [
        self.nixosModules.updates
        loader
        {
          nixpkgs.hostPlatform = pkgs.stdenv.hostPlatform.system;
          fileSystems."/".device = "none";
          system.stateVersion = "26.11";
          losos.common.updates = settings // {
            enable = true;
          };
        }
      ];
    }).config;

  grub.boot.loader.grub.devices = [ "nodev" ];
  systemdBoot.boot.loader = {
    grub.enable = false;
    systemd-boot.enable = true;
  };

  appliance = evaluate grub {
    flake = "git+file:///etc/nixos#install";
    allowReboot = true;
  };
  pure = evaluate grub {
    flake = "github:example/system#desktop";
    impure = false;
    generations = 3;
  };
  uefi = evaluate systemdBoot { flake = "git+file:///etc/nixos#install"; };
  # The type refuses a flake with no `#name`; tryEval sees the throw.
  unnamed =
    builtins.tryEval
      (evaluate grub { flake = "git+file:///etc/nixos"; }).system.autoUpgrade.flake;

  upgrade = appliance.system.autoUpgrade;
  loaders = c: c.boot.loader;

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
    (assertMsg ((loaders appliance).grub.configurationLimit == 5) "GRUB's menu is not capped")
    (assertMsg (
      (loaders uefi).systemd-boot.configurationLimit == 5
    ) "systemd-boot's menu is not capped")
    (assertMsg ((loaders uefi).grub.configurationLimit == 100) "an unused GRUB's cap is changed")
    (assertMsg (!(lib.elem "--impure" pure.system.autoUpgrade.flags)) "a pure rebuild passes --impure")
    (assertMsg ((loaders pure).grub.configurationLimit == 3) "the cap is not passed on")
    (assertMsg (!pure.system.autoUpgrade.allowReboot) "the machine reboots by default")
    (assertMsg (!unnamed.success) "a flake without a configuration name is accepted")
  ];
}
