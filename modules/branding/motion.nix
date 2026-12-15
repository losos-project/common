# The pictures a boot screen moves, drawn at build time from the salmon.
#
#   fish              fish.png, the salmon turned level, head right, and
#                     fish-square.png, the same fish centred on a
#                     transparent square, so Plymouth can turn it without
#                     cutting off the head or the tail (a turned image keeps
#                     its size)
#   hatch             one seamless tile of the hatched accent rule
#   swim { frames }   00.png, 01.png ...: one stroke of the tail, the
#                     salmon swimming in place, cut to one box so the head
#                     stays put while a theme cycles them
{
  pkgs,
  brand,
}:

let
  inherit (brand) salmon palette;
  magick = pkgs.buildPackages.imagemagick;
in
{
  # The salmon rises 35 degrees; turned back it swims level.
  fish = pkgs.runCommand "losos-boot-fish" { nativeBuildInputs = [ magick ]; } ''
    mkdir $out
    magick ${salmon} -background none -rotate 35 -trim +repage -resize 720x -strip PNG32:$out/fish.png
    magick $out/fish.png -background none -gravity center -extent 840x840 -strip PNG32:$out/fish-square.png
  '';

  # The hatched fill's stripes: 45 degrees, a third of the period in the
  # lighter teal, drawn four times larger and scaled down for soft edges.
  # The period divides the tile, so tiles meet without a seam.
  hatch = pkgs.runCommand "losos-boot-hatch.png" { nativeBuildInputs = [ magick ]; } ''
    magick -size 48x48 xc: -fx 'mod(i + j, 48) < 16 ? 1 : 0' \
      +level-colors '${palette.accent}','${palette.stripe}' -resize 12x12 -strip PNG24:$out
  '';

  # The fish is laid level (24 degrees turns its body flat), each column is
  # moved across the body by a wave that runs from head to tail, strongest
  # at the tail and nearly still at the head, as a salmon swims, and the
  # fish is turned back. Every frame is then cut to the box all of them
  # fit in.
  swim =
    {
      frames ? 16,
    }:
    pkgs.runCommand "losos-boot-swim" { nativeBuildInputs = [ magick ]; } ''
      magick ${salmon} -background none -rotate 24 +repage level.png
      w=$(magick identify -format %w level.png)
      h=$(magick identify -format %h level.png)
      mkdir swim
      for i in $(seq 0 ${toString (frames - 1)}); do
        magick level.png -background none -virtual-pixel transparent -interpolate bilinear -fx "
          along = i / w;
          reach = 0.04 + pow(max(0, 0.78 - along) / 0.78, 2);
          p{i, j - w * 0.06 * reach * sin(2 * pi * (1.1 * along + $i / ${toString frames}))}" \
          -rotate -24 -gravity center -extent ''${w}x''${h} +repage \
          PNG32:swim/$(printf %02d $i).png
      done
      box=$(magick swim/*.png -background none -compose lighten -flatten -format '%@' info:)
      mkdir $out
      for f in swim/*.png; do
        magick $f -crop "$box" +repage -resize 480x330 -strip PNG32:$out/$(basename $f)
      done
    '';
}
