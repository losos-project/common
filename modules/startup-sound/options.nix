# The options of the startup sound, under losos.common.startupSound.
{ config, lib, ... }:

let
  inherit (lib) mkOption mkEnableOption types;
in
{
  options.losos.common.startupSound = {
    enable = mkEnableOption ''
      the startup sound: after the splash opens its status panel, the box
      plays the sound once it is up, except on a nightly or upgrade
      reboot'';

    sound = mkOption {
      type = types.either types.path types.package;
      default = config.losos.common.branding.sound;
      defaultText = lib.literalExpression "config.losos.common.branding.sound";
      description = ''
        The sound to play, as a package or a file path. Defaults to the
        brand's sound, synthesized at build time; a system can substitute
        its own file or package.
      '';
    };

    after = mkOption {
      type = types.listOf types.str;
      default = [ "sound.target" ];
      example = [
        "sound.target"
        "losos-console.service"
      ];
      description = ''
        The units the sound starts after. A system with a console unit can
        add it so the sound and its panel arrive together, while others
        keep the default.
      '';
    };
  };
}
