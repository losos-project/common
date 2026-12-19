# The startup sound, under losos.common.startupSound: the box plays the
# brand's sound once it is up, as the splash opens its status panel.
#
# The sound is code, not a recording. The brand renders it at build time
# into a WAV in the store (losos.common.branding.sound). It plays on every
# playback device ALSA finds, all at once, and a box without a sound card
# plays nothing.
#
# The box reboots itself every night, and after an upgrade that changed
# the kernel. Those reboots stay quiet: when the box goes down for a
# reboot it leaves a marker, and the next start skips the sound and
# removes the marker. So the sound plays when the box is switched on, or
# comes back after a power cut, and not in the middle of the night.
{
  key = "losos-common-startup-sound";
  _file = ./default.nix;
  imports = [
    ../branding
    ./options.nix
    ./service.nix
  ];
}
