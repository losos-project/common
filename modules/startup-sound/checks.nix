# Eval-only checks of the startup sound: enabled starts the unit after the
# sound target with the brand's sound, a custom sound and after list are
# passed through, and disabled adds no unit.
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
        self.nixosModules.startup-sound
        {
          nixpkgs.hostPlatform = pkgs.stdenv.hostPlatform.system;
          boot.loader.grub.enable = false;
          fileSystems."/" = {
            device = "none";
            fsType = "tmpfs";
          };
          system.stateVersion = "26.11";
          losos.common.startupSound = {
            enable = true;
          }
          // settings;
        }
      ];
    }).config;

  customSound = pkgs.writeText "custom-startup-sound.wav" "";

  enabled = evaluate { };
  off = evaluate { enable = lib.mkForce false; };
  custom = evaluate {
    sound = customSound;
    after = [
      "sound.target"
      "losos-console.service"
    ];
  };

  unit = c: c.systemd.services.losos-startup-sound;

  check =
    name: assertions:
    assert lib.all lib.id assertions;
    pkgs.runCommand "startup-sound-${name}" { } "touch $out";
in
{
  startup-sound-eval = check "eval" [
    (assertMsg (
      enabled.losos.common.startupSound.sound.outPath
      == enabled.losos.common.branding.sound.outPath
    ) "the sound is not the brand's")
    (assertMsg (
      (unit enabled).wantedBy == [ "multi-user.target" ]
    ) "the sound does not start at multi-user")
    (assertMsg (
      (unit enabled).after == [ "sound.target" ]
    ) "the sound does not start after sound.target")
    (assertMsg (
      (unit enabled).serviceConfig.StateDirectory == "losos-startup-sound"
    ) "the sound has no state directory for its marker")
    (assertMsg (
      (unit custom).after == [
        "sound.target"
        "losos-console.service"
      ]
    ) "the custom after list is not used")
    (assertMsg (
      custom.losos.common.startupSound.sound.outPath == customSound.outPath
    ) "the custom sound is not used")
    (assertMsg (
      !(off.systemd.services ? losos-startup-sound)
    ) "a disabled sound still has a unit")
  ];
}
