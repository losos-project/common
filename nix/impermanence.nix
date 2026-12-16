# impermanence's NixOS module, as modules/impermanence imports it.
#
# Its scripted-initrd branch reads boot.initrd.systemd.enable, and nixpkgs
# has removed that option: reading it throws, which stops every evaluation
# of a system that imports the module. Where the module still has that
# read, this copy treats an option that cannot be read as the systemd
# initrd being on, the only initrd nixpkgs still has. A copy of
# impermanence without it is imported as it is.
impermanence:
let
  source = "${impermanence}/nixos.nix";
  text = builtins.readFile source;
  read = "mkIf (!config.boot.initrd.systemd.enable)";
  guarded = "mkIf (!(let r = builtins.tryEval config.boot.initrd.systemd.enable; in if r.success then r.value else true))";
  # The module's own files, which a copy elsewhere in the store must name
  # by their place in impermanence's tree.
  siblings = [
    "lib.nix"
    "mount-file.bash"
    "submodule-options.nix"
    "home-manager.nix"
    "create-directories.bash"
  ];
in
if builtins.replaceStrings [ read ] [ "" ] text == text then
  source
else
  builtins.toFile "impermanence-nixos.nix" (
    builtins.replaceStrings ([ read ] ++ map (f: "./${f}") siblings) (
      [ guarded ] ++ map (f: "${impermanence}/${f}") siblings
    ) text
  )
