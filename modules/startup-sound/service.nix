# The startup sound's unit, its playback script and the shutdown marker.
{
  config,
  lib,
  pkgs,
  ...
}:

let
  cfg = config.losos.common.startupSound;

  quiet = "/var/lib/losos-startup-sound/quiet";

  play = pkgs.writeShellApplication {
    name = "losos-startup-sound";
    runtimeInputs = [
      pkgs.alsa-utils
      pkgs.coreutils
      pkgs.gnugrep
    ];
    text = ''
      if [ -e ${quiet} ]; then
        rm -f ${quiet}
        exit 0
      fi

      # Started more than five minutes after boot, this is a configuration
      # switch bringing the unit in (the first update that carries it), not a
      # boot.
      read -r up _ </proc/uptime
      (( ''${up%.*} < 300 )) || exit 0

      # Sound drivers load from udev, sometimes after this unit starts.
      for _ in $(seq 20); do
        grep -q playback /proc/asound/pcm 2>/dev/null && break
        sleep 0.5
      done
      [ -r /proc/asound/pcm ] || exit 0

      alsactl init >/dev/null 2>&1 || true

      # Lines look like "00-03: HDMI 0 : HDMI 0 : playback 1".
      while IFS=: read -r id _ _ rest; do
        case $rest in
          *playback*) ;;
          *) continue ;;
        esac
        card=$((10#''${id%%-*}))
        device=$((10#''${id##*-}))
        aplay -q -D "plughw:$card,$device" ${cfg.sound} >/dev/null 2>&1 &
      done </proc/asound/pcm
      wait
    '';
  };

  # Runs when the unit stops, which is at shutdown: a pending reboot leaves
  # the marker for the next start.
  mark = pkgs.writeShellScript "losos-startup-sound-mark" ''
    if ${pkgs.systemd}/bin/systemctl list-jobs --no-legend | ${pkgs.gnugrep}/bin/grep -qE '(reboot|kexec)\.target'; then
      : > ${quiet}
    fi
  '';
in
{
  config = lib.mkIf cfg.enable {
    systemd.services.losos-startup-sound = {
      description = "Play the LosOS startup sound";
      wantedBy = [ "multi-user.target" ];
      # With the console up, the splash has its panel, so the sound and the
      # panel arrive together.
      after = cfg.after;
      # A nightly switch must not play it again, nor run the stop step.
      restartIfChanged = false;
      serviceConfig = {
        # simple, so nothing waits seven seconds for the sound; the unit then
        # stays active until shutdown, when ExecStop leaves the marker.
        Type = "simple";
        RemainAfterExit = true;
        ExecStart = lib.getExe play;
        ExecStop = mark;
        StateDirectory = "losos-startup-sound";
        ProtectSystem = "strict";
        ProtectHome = true;
        PrivateNetwork = true;
        PrivateTmp = true;
        NoNewPrivileges = true;
      };
    };
  };
}
