# The options of the installer medium's branding, under
# losos.common.liveBranding: what the stick calls itself and how it looks.
{ lib, ... }:

let
  inherit (lib) mkEnableOption mkOption types;
in
{
  options.losos.common.liveBranding = {
    enable = mkEnableOption ''
      renaming the installer medium from NixOS to the brand: distro
      identity, volume label, file name, boot menu, console banner and
      host name'';

    name = mkOption {
      type = types.str;
      default = "LosOS";
      description = ''
        The name on the medium's caption, boot screen, os-release and
        console banner.
      '';
    };

    id = mkOption {
      type = types.str;
      default = "losos";
      description = ''
        The `system.nixos.distroId`; nixpkgs then adds `ID_LIKE=nixos` to
        os-release.
      '';
    };

    volumeId = mkOption {
      type = types.str;
      default = "LOSOS_INSTALL";
      description = ''
        The medium's `isoImage.volumeID`, the label stage 1 finds the
        medium by (`root=LABEL=`) and a desktop shows for the stick.
      '';
    };

    isoBaseName = mkOption {
      type = types.str;
      default = "losos";
      description = ''
        The base of the ISO's file and image name; the label and system
        follow it as `<isoBaseName>-installer-<label>-<system>`.
      '';
    };

    hostName = mkOption {
      type = types.str;
      default = "losos-installer";
      description = ''
        The running medium's `networking.hostName`, apart from the
        installed boxes, which are called `losos` on the LAN.
      '';
    };

    greetingLine = mkOption {
      type = types.nullOr types.str;
      default = null;
      example = ''<<< LosOS installer 26.11, built on NixOS 26.11 (\m) - \l >>>'';
      description = ''
        The banner agetty prints above the login on every console. `null`
        builds the default from {option}`name`, the label and the release.
      '';
    };

    helpLine = mkOption {
      type = types.nullOr types.str;
      default = null;
      description = ''
        The help text agetty prints below the login. `null` uses the
        default warning about erasing fixed disks and the wireless hint.
      '';
    };

    grubTheme = mkOption {
      type = types.nullOr types.path;
      default = null;
      description = ''
        The `isoImage.grubTheme` the medium carries. UEFI boots the UKI
        straight away with no GRUB, so `null` (the default) leaves no
        theme in `/EFI/BOOT`.
      '';
    };
  };
}
