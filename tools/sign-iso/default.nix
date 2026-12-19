# losos-sign-iso: signs the installer ISO's UEFI loader in place with the
# Secure Boot db key, after `nix build`, so the key never enters a store.
{ pkgs }:
pkgs.stdenvNoCC.mkDerivation {
  name = "losos-sign-iso";
  # Bun compiles TypeScript directly to a single executable at build time
  # (sign-iso.ts spawns xorriso/mtools/sbsigntool paths when run), so the
  # runtime closure carries the signing tools and a stub binary but no Bun.
  nativeBuildInputs = [
    pkgs.bun
    pkgs.makeWrapper
  ];
  dontUnpack = true;
  buildPhase = ''
    bun build --compile --outfile=losos-sign-iso ${./sign-iso.ts}
  '';
  installPhase = ''
    mkdir -p $out/bin
    cp losos-sign-iso $out/bin/
    wrapProgram $out/bin/losos-sign-iso \
      --prefix PATH : ${
        pkgs.lib.makeBinPath [
          pkgs.xorriso
          pkgs.mtools
          pkgs.sbsigntool
          pkgs.openssl
          pkgs.coreutils
        ]
      }
  '';
}
