# The health gate: wait until every unit named is active, at most
# BOOT_HEALTH_TIMEOUT seconds, and fail if one fails or time runs out.
#
#   losos-boot-health UNIT...
#
# With BOOT_HEALTH_REBOOT=1 a failure reboots, but only on a boot that is
# being assessed and has tries left, so neither a good entry nor one on its
# last try can loop.

timeout=${BOOT_HEALTH_TIMEOUT:?}
waited=0
failed=

while :; do
  pending=
  for unit in "$@"; do
    case $(systemctl is-active "$unit" || true) in
      active) ;;
      failed)
        failed="$unit failed"
        break 2
        ;;
      *) pending=$unit ;;
    esac
  done
  [ -n "$pending" ] || exit 0
  if [ "$waited" -ge "$timeout" ]; then
    failed="$pending is not active after $timeout seconds"
    break
  fi
  sleep 2
  waited=$((waited + 2))
done

echo "Boot health gate: $failed." >&2

# Tries left on this boot: the initrd counter's record for Limine, or the
# name systemd-boot started for itself.
left=$(cat "$state/left" 2>/dev/null || true)
if [ -z "$left" ]; then
  path=$(loader_variable LoaderBootCountPath || true)
  [ -z "$path" ] || left=$(tries_left "$path" || true)
fi

if [ "${BOOT_HEALTH_REBOOT:-0}" = 1 ] && [ -n "$left" ] && [ "$left" -gt 0 ]; then
  echo "This entry has $left tries left; rebooting to spend the next." >&2
  systemctl reboot --no-block
fi
exit 1
