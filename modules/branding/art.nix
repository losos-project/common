# The still pictures, drawn at build time from the system's mark on the
# palette (brand.nix). The mark is losos.common.branding.mark, the salmon
# unless a system sets its own, so changing it changes every one of them.
# Each builder is its own derivation, so a system builds only the ones it
# uses.
#
#   logo           the mark alone, trimmed, large enough that a boot
#                  screen only ever scales it down
#   framed box     the mark fitted into a transparent box ("640x420"),
#                  centred, for a boot loader that centres its wallpaper
#   card { ... }   the mark above lines of text on a plain ground: a boot
#                  loader's background, or the splash systemd-stub shows
#
# The moving pictures of the boot screens are in motion.nix.
{
  pkgs,
  lib,
  mark,
}:

let
  magick = pkgs.buildPackages.imagemagick;

  # The mark without its transparent margin, scaled to fit a box of that
  # size and centred in it, so a picture of another shape lands in the same
  # place.
  fit = box: "${mark} -trim +repage -resize ${box} -background none -gravity center -extent ${box}";

  fonts = "${pkgs.dejavu_fonts}/share/fonts/truetype";
  typeface = {
    bold = "${fonts}/DejaVuSans-Bold.ttf";
    regular = "${fonts}/DejaVuSans.ttf";
  };

  # How a card is written: PNG for a boot loader, an uncompressed 24-bit
  # BMP for systemd-stub's .splash section.
  formats = {
    png = "-strip PNG24:$out";
    bmp = "-type TrueColor BMP3:$out";
  };

  line =
    {
      text,
      y,
      size,
      colour,
      bold ? false,
    }:
    lib.concatStringsSep " " [
      "-font ${if bold then typeface.bold else typeface.regular}"
      "-fill ${lib.escapeShellArg colour}"
      "-pointsize ${toString size}"
      "-annotate +0+${toString y} ${lib.escapeShellArg text}"
    ];
in
{
  inherit fit typeface;

  logo = pkgs.runCommand "losos-boot-logo.png" { nativeBuildInputs = [ magick ]; } ''
    magick ${mark} -trim +repage -resize 640x440 -strip PNG32:$out
  '';

  framed =
    box:
    pkgs.runCommand "losos-boot-mark-${box}.png" { nativeBuildInputs = [ magick ]; } ''
      magick ${fit box} -strip PNG32:$out
    '';

  # `size` is the picture ("800x600"), `box` and `top` where the mark
  # sits (fitted into the box, its top that far down, centred across), and
  # `lines` the text under it, each centred with its own baseline `y`.
  card =
    {
      name,
      size,
      ground,
      box,
      top,
      lines,
      format ? "png",
    }:
    pkgs.runCommand name { nativeBuildInputs = [ magick ]; } ''
      magick -size ${size} xc:${lib.escapeShellArg ground} \
        \( ${fit box} \) -gravity north -geometry +0+${toString top} -composite \
        ${lib.concatMapStringsSep " \\\n  " line lines} \
        ${formats.${format}}
    '';
}
