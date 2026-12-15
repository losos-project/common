# The brand LosOS and LosOS Desktop share: the coho salmon, the dark
# palette, the boot pictures drawn from them, a Plymouth boot screen and
# the start-up sound.
#
# Both systems take the art and the sound as read-only values under
# losos.common.branding (options.nix) and decide themselves where each one
# goes: which boot loader shows which picture, what the boot screen draws
# (its script), what it says, and when the sound plays. With
# `splash.enable` this module turns Plymouth on with that screen.
#
# Keyed, so a system that reaches it along two import paths gets it once.
{
  config,
  lib,
  pkgs,
  ...
}:

let
  cfg = config.losos.common.branding.splash;

  # The script asks for DejaVu Sans and DejaVu Sans Bold by name. The NixOS
  # module copies one font file into the initrd; this folder has both, and
  # the running system carries it at the same path, because plymouthd moves
  # into the real root with the rest of the boot and draws from there.
  fonts = pkgs.runCommand "losos-plymouth-fonts" { } ''
    mkdir -p $out
    cp ${pkgs.dejavu_fonts}/share/fonts/truetype/DejaVuSans{,-Bold}.ttf $out
  '';
in
{
  key = "losos-common-branding";

  imports = [ ./options.nix ];

  config = lib.mkIf cfg.enable {
    boot.plymouth = {
      enable = true;
      theme = "losos";
      themePackages = [ cfg.theme ];
      inherit (cfg) logo;
    };

    boot.initrd.systemd.contents."/etc/plymouth/fonts".source = lib.mkForce fonts;
    environment.etc."plymouth/fonts".source = fonts;

    # Errors only, so the kernel does not write over the splash. Every
    # message is still in the journal and behind Esc.
    boot.consoleLogLevel = lib.mkDefault 3;
    # A serial console on the command line (a VM's, say) would otherwise
    # turn the screen's splash into the text log.
    boot.kernelParams = [ "plymouth.ignore-serial-consoles" ];
  };
}
