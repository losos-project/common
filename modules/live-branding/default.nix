# What the installer medium calls itself: LosOS, or whatever the options
# say. The stock installer profile names everything after NixOS: the boot
# menu and its background, the volume label, the file name, the console
# banner, the host name, os-release and the "Welcome to" line systemd
# prints at boot. This module renames each of them.
#
# Internal names stay as they are, because tools read them: the `nixos`
# user, /etc/nixos, `nixos-install`, `/etc/NIXOS`, the kernel's own
# version string and the boot units nixpkgs names after itself ("NixOS
# Activation").
{
  config,
  lib,
  pkgs,
  ...
}:

let
  cfg = config.losos.common.liveBranding;
  inherit (config.system.nixos) release label;
  inherit (config.losos.common.branding) art palette;
  inherit (palette) ground ink muted;

  # The name and the tag under the salmon.
  caption = sizes: tag: [
    {
      text = cfg.name;
      inherit (sizes.name) y size;
      colour = ink;
      bold = true;
    }
    {
      text = tag;
      inherit (sizes.tag) y size;
      colour = muted;
    }
  ];

  # The syslinux menu draws its rows over the lower half; the logo, the
  # name and the tag sit above them.
  background = art.card {
    name = "losos-installer-background.png";
    size = "800x600";
    inherit ground;
    box = "220x150";
    top = 52;
    lines = caption {
      name = {
        y = 218;
        size = 46;
      };
      tag = {
        y = 282;
        size = 17;
      };
    } "installer ${label}";
  };

  # systemd-stub centres this on a black screen, so the ground is black
  # and nothing frames it.
  stubSplash = art.card {
    name = "losos-installer-splash.bmp";
    size = "480x360";
    ground = "black";
    box = "260x180";
    top = 36;
    format = "bmp";
    lines = caption {
      name = {
        y = 232;
        size = 46;
      };
      tag = {
        y = 300;
        size = 17;
      };
    } label;
  };

  greetingLine =
    if cfg.greetingLine != null then
      cfg.greetingLine
    else
      ''<<< ${cfg.name} installer ${label}, built on NixOS ${release} (\m) - \l >>>'';

  helpLine =
    if cfg.helpLine != null then
      cfg.helpLine
    else
      ''
        This stick installs ${cfg.name} and erases every fixed disk in the machine.
        The installer runs by itself on the first console (Alt+F1).

        To set up a wireless connection, run `nmtui`.
      '';
in
{
  key = "losos-common-live-branding";
  _file = ./default.nix;
  imports = [
    ../branding
    ./options.nix
  ];

  config = lib.mkIf cfg.enable {
    # ID is the configured id, and nixpkgs then adds ID_LIKE=nixos. The
    # installed box keeps ID=nixos (modules/branding); nothing ever
    # switches this system.
    system.nixos.distroId = cfg.id;
    system.nixos.extraOSReleaseArgs.PRETTY_NAME = "${cfg.name} installer ${label}, built on NixOS ${release}";

    # Apart from the installed boxes, which are called `losos` on the LAN.
    networking.hostName = cfg.hostName;

    # The label stage 1 finds the medium by (`root=LABEL=`), and the one
    # a desktop shows for the stick.
    isoImage.volumeID = cfg.volumeId;
    # Above iso-image.nix's plain definition, below the mkForce a
    # closure-carrying medium uses.
    image.baseName = lib.mkOverride 60 "${cfg.isoBaseName}-installer-${label}-${pkgs.stdenv.hostPlatform.system}";

    # BIOS boot menu (syslinux). The entry itself reads the configured
    # name from distroName and the label.
    isoImage.splashImage = background;
    # VSHIFT moves the menu below the logo, and every *ROW below counts
    # from the shifted top, so 14 and 15 land on screen rows 33 and 34.
    isoImage.syslinuxTheme = ''
      MENU RESOLUTION 800 600
      MENU CLEAR
      MENU ROWS 6
      MENU VSHIFT 19
      MENU CMDLINEROW 13
      MENU TIMEOUTROW 14
      MENU TABMSGROW  15
      MENU HELPMSGROW 16
      MENU HELPMSGENDROW 16
      MENU MARGIN 18

      #                                FG:AARRGGBB  BG:AARRGGBB   shadow
      MENU COLOR BORDER       30;44      #00000000    #00000000   none
      MENU COLOR SCREEN       37;40      #FFE2E8EE    #00000000   none
      MENU COLOR TABMSG       31;40      #FF94A2B0    #00000000   none
      MENU COLOR TIMEOUT      1;37;40    #FFE2E8EE    #00000000   none
      MENU COLOR TIMEOUT_MSG  37;40      #FF94A2B0    #00000000   none
      MENU COLOR CMDMARK      1;36;40    #FF48B3C0    #00000000   none
      MENU COLOR CMDLINE      37;40      #FFE2E8EE    #00000000   none
      MENU COLOR TITLE        1;36;44    #FFE2E8EE    #00000000   none
      MENU COLOR UNSEL        37;44      #FFE2E8EE    #00000000   none
      MENU COLOR HOTKEY       1;37;44    #FFE2E8EE    #00000000   none
      MENU COLOR SEL          7;37;40    #FF0A0E12    #FF48B3C0   none
      MENU COLOR HOTSEL       1;7;37;40  #FF0A0E12    #FF48B3C0   none
    '';

    # UEFI boots the UKI straight away, with no GRUB and so no GRUB
    # theme; without this the medium still carries NixOS's theme in
    # /EFI/BOOT unless a theme is configured.
    isoImage.grubTheme = cfg.grubTheme;
    system.build.bootSplash = stubSplash;

    # The banner agetty prints above the login on every console.
    services.getty.greetingLine = greetingLine;
    services.getty.helpLine = lib.mkForce helpLine;
  };
}
