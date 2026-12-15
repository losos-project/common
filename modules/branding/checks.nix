# The branding module's checks, x86_64 only: build the still pictures, the
# moving ones, a theme with a one-line script, and render the sound, through
# a NixOS evaluation of the module so the options are checked as well.
{
  pkgs,
  nixpkgs,
  self,
}:

let
  system = nixpkgs.lib.nixosSystem {
    modules = [
      self.nixosModules.branding
      (
        { config, ... }:
        let
          inherit (config.losos.common.branding) art palette;
        in
        {
          nixpkgs.hostPlatform = "x86_64-linux";
          boot.loader.grub.enable = false;
          fileSystems."/".device = "none";
          system.stateVersion = "26.11";
          losos.common.branding.splash = {
            enable = true;
            script = pkgs.writeText "check.script" "Window.SetBackgroundTopColor(ground.r, ground.g, ground.b);\n";
            variables.name = "LosOS";
            images = {
              "hatch.png" = art.hatch;
              "fish.png" = "${art.fish}/fish.png";
            };
            swatches.accent = palette.accent;
          };
        }
      )
    ];
  };
  branding = system.config.losos.common.branding;
  inherit (branding) art palette;
in
pkgs.lib.optionalAttrs (pkgs.stdenv.hostPlatform.system == "x86_64-linux") {
  branding = pkgs.runCommand "branding-check" { } ''
    mkdir -p $out
    ln -s ${art.logo} $out/logo.png
    ln -s ${art.framed "640x420"} $out/framed.png
    ln -s ${
      art.card {
        name = "card.bmp";
        size = "480x320";
        ground = "black";
        box = "300x200";
        top = 20;
        format = "bmp";
        lines = [
          {
            text = "LosOS";
            y = 236;
            size = 30;
            colour = palette.ink;
            bold = true;
          }
        ];
      }
    } $out/card.bmp
    ln -s ${art.swim { frames = 2; }} $out/swim
    ln -s ${branding.splash.theme} $out/theme
    ln -s ${branding.sound} $out/sound.wav
    grep -q '^name = "LosOS";$' ${branding.splash.theme}/share/plymouth/themes/losos/losos.script
    test "$(head -c 4 ${branding.sound})" = RIFF
  '';
}
