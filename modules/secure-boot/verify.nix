# Stage 1: hash the system image on the medium against the value the
# signed command line carries, before it is mounted. Ordered like the ISO
# module's own copytoram unit, which also runs between the medium and the
# store mount.
{
  lib,
  pkgs,
  mediumHashParam,
  roStoreMount,
}:
{
  boot.initrd.systemd.services.losos-verify-medium = {
    description = "Verify the medium's system image against the signed hash";
    requiredBy = [ roStoreMount ];
    before = [
      roStoreMount
      "initrd-switch-root.target"
    ];
    unitConfig = {
      RequiresMountsFor = "/sysroot/iso";
      ConditionKernelCommandLine = mediumHashParam;
    };
    serviceConfig = {
      Type = "oneshot";
      RemainAfterExit = true;
      StandardOutput = "journal";
      StandardError = "journal";
    };
    path = [ pkgs.coreutils ];
    script = ''
      # To the journal, and straight to /dev/console: the screen, or
      # whatever the last console= on the command line names. Not
      # StandardOutput=journal+console, whose console half is journald's
      # forwarding and lands wherever journald's TTYPath points (a serial
      # port under the test instrumentation), leaving the screen blank
      # at the one moment the owner must read it.
      say() {
        echo "$1"
        echo "$1" > /dev/console 2>/dev/null || true
      }
      # No sed in the systemd initrd; bash does the parsing. This unit's PATH
      # holds coreutils alone, so systemctl goes by its path.
      expected=
      for word in $(cat /proc/cmdline); do
        case "$word" in
          ${mediumHashParam}=*) expected=''${word#*=} ;;
        esac
      done
      say "LosOS: verifying the medium's system image against the signed hash (a few seconds)"
      actual=$(sha256sum /sysroot/iso/nix-store.squashfs | cut -d' ' -f1)
      if [ "$actual" != "$expected" ]; then
        # The boot screen would cover the warning.
        if [ -x /bin/plymouth ]; then /bin/plymouth quit || true; fi
        say "LosOS: THE MEDIUM HAS BEEN ALTERED: its system image does not match the hash"
        say "LosOS: in the signed loader (expected $expected, found $actual). Refusing to start it."
        sleep 5
        /bin/systemctl --no-block poweroff
        exit 1
      fi
      say "LosOS: the medium's system image matches the signed hash"
    '';
  };
}
