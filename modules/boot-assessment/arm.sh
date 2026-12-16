# Arm the counter for the system just installed as GRUB's default entry.
#
#   losos-boot-arm SYSTEM
#
# BOOT_TRIES is the number of starts a new generation gets, BOOT_GRUB_CFG
# the grub.cfg NixOS has just written. A generation that already ran out
# of tries keeps none, so a rebuild of the same system cannot try it again.

new=$(system_name "${1:?}")
good=$(env_get losos_good)

# The path of the menu entry that starts a system, such as "1>2": the
# position of each menu and submenu on the way, counted from 0.
menu_path() {
  awk -v init="init=/nix/store/$1/init" '
    BEGIN { depth = 0 }
    /^[ \t]*(menuentry|submenu)[ \t].*\{[ \t]*$/ {
      at[depth] = count[depth]++
      depth++
      count[depth] = 0
      next
    }
    /^[ \t]*\}[ \t]*$/ && depth > 0 { depth--; next }
    /^[ \t]*linux[ \t]/ {
      for (i = 2; i <= NF; i++) if ($i == init) {
        path = at[0]
        for (d = 1; d < depth; d++) path = path ">" at[d]
        print path
        exit
      }
    }
  ' "${BOOT_GRUB_CFG:?}"
}

if [ "$new" = "$good" ]; then
  env_edit unset losos_trial losos_tries losos_fallback
  echo "Boot assessment: $new is known good."
  exit 0
fi

fallback=
[ -z "$good" ] || fallback=$(menu_path "$good")
if [ -z "$fallback" ]; then
  env_edit unset losos_trial losos_tries losos_fallback
  echo "Boot assessment: no known good entry in the menu to fall back to; $new is not counted." >&2
  exit 0
fi

if [ "$new" = "$(env_get losos_failed)" ]; then
  tries=0
elif [ "$new" = "$(env_get losos_trial)" ]; then
  tries=$(env_get losos_tries)
else
  tries=
fi
tries=${tries:-${BOOT_TRIES:?}}

env_edit set losos_trial="$new" losos_tries="$tries" losos_fallback="$fallback"
echo "Boot assessment: $new has $tries tries before entry $fallback starts instead."
