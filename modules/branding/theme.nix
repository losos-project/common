# The Plymouth theme package: a script theme called `losos`, made of the
# system's own drawing code (splash.script) and the pictures it asks for.
#
# Above the script go the colours it draws in, as the 0..1 fractions
# Plymouth's script language wants (`ground.r`, `ground.g`, `ground.b`),
# then its variables (`name = "LosOS";`). The pictures land in the theme's
# directory under the names the script loads them by; each swatch is an
# 8x8 picture of one colour, for a script to scale into a bar or a panel.
{
  pkgs,
  lib,
  splash,
}:

let
  fraction = hex: i: toString ((lib.fromHexString (builtins.substring i 2 hex)) / 255.0);

  colour = name: hex: ''
    ${name}.r = ${fraction hex 1};
    ${name}.g = ${fraction hex 3};
    ${name}.b = ${fraction hex 5};
  '';

  variable =
    name: value:
    "${name} = ${if builtins.isString value then builtins.toJSON value else toString value};\n";

  preamble = pkgs.writeText "losos-plymouth-preamble" (
    lib.concatStrings (lib.mapAttrsToList colour splash.colours)
    + lib.concatStrings (lib.mapAttrsToList variable splash.variables)
  );
in
pkgs.runCommand "losos-plymouth-theme"
  {
    nativeBuildInputs = [ pkgs.buildPackages.imagemagick ];
  }
  ''
    dir=$out/share/plymouth/themes/losos
    mkdir -p $dir
    ${lib.concatStrings (
      lib.mapAttrsToList (name: file: ''
        cp ${file} $dir/${name}
      '') splash.images
    )}
    ${lib.concatStrings (
      lib.mapAttrsToList (name: hex: ''
        magick -size 8x8 xc:'${hex}' PNG24:$dir/${name}.png
      '') splash.swatches
    )}
    cat ${preamble} ${splash.script} > $dir/losos.script
    cat > $dir/losos.plymouth <<EOF
    [Plymouth Theme]
    Name=LosOS
    Description=${splash.description}
    ModuleName=script

    [script]
    ImageDir=$dir
    ScriptFile=$dir/losos.script
    EOF
  ''
