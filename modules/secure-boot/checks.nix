# Eval-only checks of Secure Boot: disabled leaves iso-image's own EFI
# boot alone, enabled replaces the EFI partition image with the UKI one,
# suppresses the random-seed unit, adds the verify unit and its command
# line parameter; custom names put the certificate at the chosen path.
{
  pkgs,
  self,
  nixpkgs,
}:

let
  inherit (nixpkgs) lib;
  inherit (lib) assertMsg hasInfix;
  isoImage = import "${nixpkgs}/nixos/modules/installer/cd-dvd/iso-image.nix";
  utils = import "${nixpkgs}/nixos/lib/utils.nix" {
    inherit (nixpkgs) lib;
    inherit pkgs;
    config = { };
  };

  evaluate =
    settings:
    (lib.nixosSystem {
      modules = [
        isoImage
        self.nixosModules.secure-boot
        {
          nixpkgs.hostPlatform = pkgs.stdenv.hostPlatform.system;
          boot.loader.grub.enable = false;
          fileSystems."/" = {
            device = "none";
            fsType = "tmpfs";
          };
          system.stateVersion = "26.11";
          losos.common.secureBoot = {
            enable = true;
          }
          // settings;
        }
      ];
    }).config;

  cert = builtins.toFile "check-cert.pem" "-----BEGIN CERTIFICATE-----\n";
  enabled = evaluate { };
  custom = evaluate {
    certFile = cert;
    efiDirName = "custom";
    certName = "custom-db";
    mediumHashParam = "custom.medium.sha256";
  };
  off = evaluate { enable = lib.mkForce false; };

  verify = c: c.boot.initrd.systemd.services.losos-verify-medium;

  roStoreMount = "${utils.escapeSystemdPath "/sysroot/nix/.ro-store"}.mount";

  check =
    name: assertions:
    assert lib.all lib.id assertions;
    pkgs.runCommand "secure-boot-${name}" { } "touch $out";
in
{
  secure-boot-eval = check "eval" [
    (assertMsg (
      enabled.system.build.uki.name == "losos-installer-uki"
    ) "the default medium does not export its UKI")
    (assertMsg (enabled.system.build ? efiImage) "the default medium has no EFI image")
    (assertMsg (
      enabled.isoImage.makeEfiBootable == false
    ) "the default medium still makes its own EFI boot")
    (assertMsg (builtins.elem "systemd-boot-random-seed.service" enabled.systemd.suppressedSystemUnits) "the random-seed unit is not suppressed")
    (assertMsg (
      (verify enabled).unitConfig.ConditionKernelCommandLine == "losos.medium.sha256"
    ) "the default verify unit does not read the default parameter")
    (assertMsg (hasInfix "losos.medium.sha256" (verify enabled).script) "the default verify script does not parse the default parameter")
    (assertMsg (
      (verify enabled).requiredBy == [ roStoreMount ]
    ) "the verify unit is not required by the read-only store mount")

    (assertMsg (hasInfix "/bin/systemctl --no-block poweroff" (verify enabled).script) "the verify script does not name systemctl by its path, which its PATH does not hold")

    (assertMsg (
      custom.losos.common.secureBoot.mediumHashParam == "custom.medium.sha256"
    ) "the custom parameter option is ignored")
    (assertMsg (
      custom.losos.common.secureBoot.efiDirName == "custom"
    ) "the custom EFI directory option is ignored")
    (assertMsg (
      custom.losos.common.secureBoot.certName == "custom-db"
    ) "the custom certificate name option is ignored")
    (assertMsg (
      (verify custom).unitConfig.ConditionKernelCommandLine == "custom.medium.sha256"
    ) "the custom verify unit does not read the custom parameter")
    (assertMsg (hasInfix "custom.medium.sha256" (verify custom).script) "the custom verify script does not parse the custom parameter")
    (assertMsg (
      custom.system.build.uki.name == "losos-installer-uki"
    ) "the custom medium does not export its UKI")

    (assertMsg (
      off.system.build.uki.name != "losos-installer-uki"
    ) "a disabled module overrides the UKI")
    (assertMsg (!(off.system.build ? efiImage)) "a disabled module builds an EFI image")
    (assertMsg (
      !(off.boot.initrd.systemd.services ? losos-verify-medium)
    ) "a disabled module adds the verify unit")
  ];
}
