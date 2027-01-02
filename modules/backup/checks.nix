# Checks of the backup scripts: eval of the options, and a backup and a
# restore run in the build sandbox against a local restic repository, which
# shows the credential filter, the hooks, the report and the put-back.
{
  pkgs,
  self,
  nixpkgs,
}:

let
  inherit (nixpkgs) lib;
  inherit (lib) assertMsg;

  # Stands for a folder in the build directory, whose path is known only to
  # the build: the sandbox has it at /build, a build without one has not.
  # Not /tmp: restic restores every parent directory's owner too, and the
  # sandbox's /tmp belongs to nobody.
  root = "/build-directory/backup-check";
  config =
    (lib.nixosSystem {
      modules = [
        self.nixosModules.backup
        {
          nixpkgs.hostPlatform = pkgs.stdenv.hostPlatform.system;
          fileSystems."/" = {
            device = "none";
            fsType = "tmpfs";
          };
          boot.loader.grub.devices = [ "nodev" ];
          system.stateVersion = "26.11";
          losos.common.backup = {
            enable = true;
            prefix = "check";
            workDir = "${root}/work";
            paths = [
              "${root}/data"
              "${root}/missing"
            ];
            exclude = [ "${root}/data/skip" ];
            hooks = {
              credential = ''export SEEN_EXTRA="''${EXTRA:-unset}"'';
              prepare = ''echo "$SEEN_EXTRA" > "$stage/note"'';
              putBack = ''cp "$staged/note" ${root}/note-back'';
            };
          };
        }
      ];
    }).config;
  inherit (config.losos.common.backup) scripts;
in
{
  backup-options =
    assert assertMsg (lib.elem "d ${root}/work 0700 root root -" config.systemd.tmpfiles.rules)
      "the work directory is not private";
    assert assertMsg (lib.getName scripts.backup == "check-backup") "the prefix is not used";
    pkgs.runCommand "backup-options" { } "touch $out";

  backup-round-trip =
    pkgs.runCommand "backup-round-trip"
      {
        nativeBuildInputs = [ pkgs.jq ];
      }
      ''
        r="$NIX_BUILD_TOP/backup-check"
        for script in ${lib.getExe scripts.backup} ${lib.getExe scripts.restore}; do
          substitute "$script" "$(basename "$script")" --replace-fail ${root} "$r"
        done
        chmod +x check-backup check-restore
        rm -rf "$r"
        mkdir -p "$r"/data/sub "$r"/data/skip "$r"/creds
        echo one > "$r"/data/a
        echo two > "$r"/data/sub/b
        echo no > "$r"/data/skip/c
        printf 'RESTIC_REPOSITORY=%s\nEXTRA=leaked\nPATH=/nowhere\n' "$r/repo" > "$r"/creds/backup-bucket
        echo password > "$r"/password
        export CREDENTIALS_DIRECTORY="$r"/creds RESTIC_PASSWORD_FILE="$r"/password

        ./check-backup
        test "$(jq -r .files "$r"/work/last.json)" -ge 3
        jq -e '.snapshot | test("^[0-9a-f]{64}$")' "$r"/work/last.json
        test ! -e "$r"/work/stage

        echo changed > "$r"/data/a
        echo new > "$r"/data/extra
        ./check-restore
        test "$(cat "$r"/data/a)" = one
        test "$(cat "$r"/data/sub/b)" = two
        test ! -e "$r"/data/extra
        # Only the known names left the credential.
        test "$(cat "$r"/note-back)" = unset
        test ! -e "$r"/work/restore
        rm -rf "$r"
        touch $out
      '';
}
