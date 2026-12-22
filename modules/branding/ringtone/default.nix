# The default incoming call ringtone, rendered from code at build time
# (render.py): numpy and scipy with fixed seeds, so every build gives the
# same samples.
{ pkgs }:
pkgs.runCommand "losos-ringtone.wav"
  {
    nativeBuildInputs = [
      (pkgs.buildPackages.python3.withPackages (ps: [
        ps.numpy
        ps.scipy
      ]))
    ];
  }
  ''
    python3 ${./.}/render.py $out
  ''
