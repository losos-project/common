# ContainerDisk OCI image wrapping nix/vm-image.nix with the QCOW2 disk at
# /disk/losos-vm.qcow2, ready for losos-machine's Source::Registry (docker://).
{
  pkgs,
  vmImage,
}:

let
  diskLayer = pkgs.runCommand "losos-vm-disk-layer" { } ''
    mkdir -p $out/disk
    cp ${vmImage}/nixos.qcow2 $out/disk/losos-vm.qcow2
  '';
in
pkgs.dockerTools.buildImage {
  name = "ghcr.io/losos-project/common";
  tag = "vm";
  copyToRoot = [ diskLayer ];
  config = {
    Labels = {
      "org.opencontainers.image.source" = "https://github.com/losos-project/common";
      "org.opencontainers.image.description" =
        "LosOS VM containerDisk: a lean NixOS QCOW2 guest built from losos-project/common";
      "org.opencontainers.image.licenses" = "AGPL-3.0-or-later";
    };
  };
}
