# The losos-system crate: the daemon, its client and the files a system
# installs beside them. modules/system-control builds it from here.
{ lib, rustPlatform }:
rustPlatform.buildRustPackage {
  pname = "losos-system";
  version = "0.1.0";
  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ../Cargo.toml
      ../Cargo.lock
      ../crates
    ];
  };
  cargoLock.lockFile = ../Cargo.lock;
  cargoBuildFlags = [
    "-p"
    "losos-system"
  ];
  cargoTestFlags = [
    "-p"
    "losos-system"
  ];

  # The D-Bus policy and activation file and the polkit actions are plain
  # data, and services.dbus.packages and security.polkit read them from
  # share/ of the package.
  postInstall = ''
    cp -r crates/system/data/. $out/share/
  '';
  meta.mainProgram = "losos-system";
}
