# The brand both systems draw: the salmon and the dark palette.
#
# Plain data with no package set, so a build outside a NixOS configuration
# can take it too (LosOS's sign-in page logo). The flake exports it as
# lib.branding, and the module (default.nix) as read-only options.
{
  # A live coho salmon cut out of a NOAA Fisheries photo (art/CREDITS.md):
  # 512 px square on a transparent ground, the fish rising from left to
  # right. Every boot picture is drawn from it at build time.
  salmon = ./art/salmon.png;

  credits = ./art/CREDITS.md;

  # The dark scheme of the design tokens the admin pages and the desktop
  # share, as "#rrggbb".
  palette = {
    ground = "#0a0e12";
    ink = "#e2e8ee";
    muted = "#94a2b0";
    accent = "#48b3c0";
    # The accent under 28% white: the stripes of the hatched fill.
    stripe = "#7bc8d1";
    # A sunk track, and the hairline around it.
    sunk = "#10171d";
    line = "#212c36";
  };
}
