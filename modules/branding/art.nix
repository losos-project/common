# The still pictures, drawn at build time from the salmon on the palette
# (brand.nix), so replacing salmon.png replaces every one of them. Each
# builder is its own derivation, so a system builds only the ones it uses.
#
#   logo           the salmon alone, trimmed, large enough that a boot
#                  screen only ever scales it down
#   framed box     the salmon fitted into a transparent box ("640x420"),
#                  centred, for a boot loader that centres its wallpaper
#   card { ... }   the salmon above lines of text on a plain ground: a boot
#                  loader's background, or the splash systemd-stub shows
#
# The moving pictures of the boot screens are in motion.nix.
{
  pkgs,
  lib,
  brand,
}:

let
  inherit (brand) salmon;
  magick = pkgs.buildPackages.imagemagick;

  # The salmon without its transparent margin, scaled to fit a box of that
  # size and centred in it, so a picture of another shape lands in the same
  # place.
  fit = box: "${salmon} -trim +repage -resize ${box} -background none -gravity center -extent ${box}";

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
    magick ${salmon} -trim +repage -resize 640x440 -strip PNG32:$out
  '';

  framed =
    box:
    pkgs.runCommand "losos-boot-salmon-${box}.png" { nativeBuildInputs = [ magick ]; } ''
      magick ${fit box} -strip PNG32:$out
    '';

  # `size` is the picture ("800x600"), `box` and `top` where the salmon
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
