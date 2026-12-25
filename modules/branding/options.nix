# losos.common.branding: the brand as read-only values, and the boot
# screen as options. What each system calls itself, what its boot screen
# draws and says, and which boot loader shows which picture are the
# system's own; the drawing code arrives through `splash.script`.
{
  config,
  lib,
  pkgs,
  ...
}:

let
  inherit (lib) mkOption types;
  cfg = config.losos.common.branding;
  brand = import ./brand.nix;
  readOnly =
    type: description: default:
    mkOption {
      inherit type description default;
      readOnly = true;
    };
in
{
  options.losos.common.branding = {
    salmon =
      readOnly types.path "The salmon every picture is drawn from (art/salmon.png)."
        brand.salmon;

    mark = mkOption {
      type = types.path;
      default = brand.salmon;
      defaultText = lib.literalExpression "config.losos.common.branding.salmon";
      description = ''
        The system's logo, a PNG on a transparent ground: what `logo`,
        `framed` and `card` draw, and so the boot loaders' pictures. LosOS's
        is the salmon alone; LosOS Desktop puts a monitor behind it. The
        moving pictures (`fish`, `swim`) are always the salmon.
      '';
    };

    palette =
      readOnly (types.attrsOf types.str) "The dark palette, as \"#rrggbb\" by name."
        brand.palette;

    art =
      readOnly types.raw
        ''
          The picture builders (art.nix and motion.nix): `logo`, `framed`,
          `card`, `fish`, `hatch` and `swim`, each a derivation or a function
          that returns one. Only the ones a system uses are built.
        ''
        (
          import ./art.nix {
            inherit pkgs lib;
            inherit (cfg) mark;
          }
          // import ./motion.nix { inherit pkgs brand; }
        );

    grub = {
      name = mkOption {
        type = types.str;
        default = "LosOS";
        description = "The name GRUB's theme shows above the menu.";
      };
      version = mkOption {
        type = types.str;
        default = "";
        example = "v0.8.0";
        description = "The release GRUB's theme shows under the name.";
      };
      theme =
        readOnly types.package
          ''
            boot.loader.grub.theme: the menu on the salmon card, from the name
            and version above (grub.nix). Its background.png is the splash.
          ''
          (
            import ./grub.nix {
              inherit pkgs;
              inherit (cfg) art palette;
              inherit (cfg.grub) name version;
            }
          );
    };

    sound = readOnly types.package ''
      The start-up sound as a 48 kHz, 16-bit stereo WAV: the launch film's
      closing bars, synthesised at build time (sound/render.py). How and
      when it plays is each system's own.
    '' (import ./sound { inherit pkgs; });

    ringtone = readOnly types.package ''
      The default incoming call ringtone as a 48 kHz, 16-bit stereo WAV: a
      140 BPM phonk remix of Windows Phone 8.1 Ringtones — Trance,
      synthesised at build time (ringtone/render.py) as an 8-bar loop.
    '' (import ./ringtone { inherit pkgs; });

    splash = {
      enable = lib.mkEnableOption ''
        the boot screen: Plymouth with the `losos` theme built from
        `splash.script`, its fonts in the initrd and the running system,
        and a quiet console under it'';

      script = mkOption {
        type = types.path;
        description = ''
          The theme's drawing code in Plymouth's script language. Each
          system draws its own screen: it gets the colours and variables
          below as globals, and loads the images and swatches by name.
        '';
      };

      description = mkOption {
        type = types.str;
        default = "The LosOS salmon and how far the boot has got";
        description = "The theme's Description line.";
      };

      colours = mkOption {
        type = types.attrsOf types.str;
        default = {
          inherit (cfg.palette)
            ground
            ink
            muted
            accent
            ;
        };
        defaultText = lib.literalExpression "{ inherit (palette) ground ink muted accent; }";
        description = ''
          Colours handed to the script, "#rrggbb" by name; each becomes
          `<name>.r`, `.g` and `.b` from 0 to 1.
        '';
      };

      variables = mkOption {
        type = types.attrsOf (types.either types.str types.int);
        default = { };
        example = {
          name = "LosOS";
        };
        description = ''
          Globals set above the script, such as the name its captions say
          ("<name> is starting").
        '';
      };

      images = mkOption {
        type = types.attrsOf types.path;
        default = { };
        description = "Pictures the script loads, by the file name it asks for.";
      };

      swatches = mkOption {
        type = types.attrsOf types.str;
        default = { };
        example = {
          accent = "#48b3c0";
        };
        description = ''
          One-colour 8x8 pictures, "#rrggbb" by name, written as
          `<name>.png` for the script to scale into bars and panels.
        '';
      };

      logo = mkOption {
        type = types.path;
        default = cfg.art.logo;
        defaultText = lib.literalExpression "config.losos.common.branding.art.logo";
        description = "boot.plymouth.logo: the logo Plymouth's own themes show.";
      };

      theme = readOnly types.package "The theme package built from the options above." (
        import ./theme.nix {
          inherit pkgs lib;
          inherit (cfg) splash;
        }
      );
    };
  };
}
