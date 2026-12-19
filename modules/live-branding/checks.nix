# Eval-only checks of live branding: the enabled default renames the
# medium to LosOS with its volume label, host name, banner and boot files;
# custom options replace them, and disabled changes nothing. iso-image is
# imported because the module sets isoImage.* options.
{
  pkgs,
  self,
  nixpkgs,
}:

let
  inherit (nixpkgs) lib;
  inherit (lib) assertMsg hasInfix;
  isoImage = import "${nixpkgs}/nixos/modules/installer/cd-dvd/iso-image.nix";

  evaluate =
    settings:
    (lib.nixosSystem {
      modules = [
        isoImage
        self.nixosModules.live-branding
        {
          nixpkgs.hostPlatform = pkgs.stdenv.hostPlatform.system;
          boot.loader.grub.enable = false;
          fileSystems."/" = {
            device = "none";
            fsType = "tmpfs";
          };
          system.stateVersion = "26.11";
          losos.common.liveBranding = {
            enable = true;
          }
          // settings;
        }
      ];
    }).config;

  theme = pkgs.writeText "test-grub-theme" "";
  defaults = evaluate { };
  custom = evaluate {
    name = "TestOS";
    id = "testos";
    volumeId = "TEST_INSTALL";
    isoBaseName = "test";
    hostName = "test-installer";
    greetingLine = "welcome";
    helpLine = "help";
    grubTheme = theme;
  };
  off = evaluate { enable = lib.mkForce false; };

  label = defaults.system.nixos.label;
  release = defaults.system.nixos.release;

  check =
    name: assertions:
    assert lib.all lib.id assertions;
    pkgs.runCommand "live-branding-${name}" { } "touch $out";
in
{
  live-branding-eval = check "eval" [
    (assertMsg (defaults.system.nixos.distroId == "losos") "the default distroId is not losos")
    (assertMsg (
      defaults.system.nixos.extraOSReleaseArgs.PRETTY_NAME
      == "LosOS installer ${label}, built on NixOS ${release}"
    ) "the default os-release pretty name is wrong")
    (assertMsg (defaults.networking.hostName == "losos-installer") "the default host name is wrong")
    (assertMsg (defaults.isoImage.volumeID == "LOSOS_INSTALL") "the default volume label is wrong")
    (assertMsg (
      defaults.image.baseName == "losos-installer-${label}-${pkgs.stdenv.hostPlatform.system}"
    ) "the default image base name is wrong")
    (assertMsg (defaults.isoImage.splashImage != null) "the default BIOS splash is missing")
    (assertMsg (hasInfix "MENU VSHIFT 19" defaults.isoImage.syslinuxTheme) "the default syslinux theme is not used")
    (assertMsg (defaults.isoImage.grubTheme == null) "the default grub theme is not null")
    (assertMsg (defaults.system.build.bootSplash != null) "the default stub splash is missing")
    (assertMsg (
      defaults.services.getty.greetingLine
      == ''<<< LosOS installer ${label}, built on NixOS ${release} (\m) - \l >>>''
    ) "the default greeting is wrong")
    (assertMsg (hasInfix "This stick installs LosOS" defaults.services.getty.helpLine) "the default help line is wrong")

    (assertMsg (custom.system.nixos.distroId == "testos") "the custom distroId is ignored")
    (assertMsg (
      custom.system.nixos.extraOSReleaseArgs.PRETTY_NAME
      == "TestOS installer ${label}, built on NixOS ${release}"
    ) "the custom os-release pretty name is wrong")
    (assertMsg (custom.networking.hostName == "test-installer") "the custom host name is ignored")
    (assertMsg (custom.isoImage.volumeID == "TEST_INSTALL") "the custom volume label is ignored")
    (assertMsg (
      custom.image.baseName == "test-installer-${label}-${pkgs.stdenv.hostPlatform.system}"
    ) "the custom image base name is wrong")
    (assertMsg (custom.services.getty.greetingLine == "welcome") "the custom greeting is ignored")
    (assertMsg (custom.services.getty.helpLine == "help") "the custom help line is ignored")
    (assertMsg (custom.isoImage.grubTheme == theme) "the custom grub theme is ignored")

    (assertMsg (off.system.nixos.distroId == "nixos") "a disabled module changes the distroId")
    (assertMsg (off.networking.hostName != "losos-installer") "a disabled module sets the host name")
    (assertMsg (off.isoImage.volumeID != "LOSOS_INSTALL") "a disabled module sets the volume label")
    (assertMsg (
      !(off.system.build ? bootSplash) || off.system.build.bootSplash == null
    ) "a disabled module sets the stub splash")
  ];
}
