# The health gate, then the blessing.
#
#   losos-boot-health UNIT...
#
# Waits, at most BOOT_HEALTH_TIMEOUT seconds, until multi-user.target and
# every unit named are active. A pass records the booted system as known
# good. A failure on a generation still being tried reboots, so the next
# start spends the next try or falls back. BOOTED is /run/booted-system.

booted=$(system_name "${BOOTED:-/run/booted-system}")
timeout=${BOOT_HEALTH_TIMEOUT:?}
waited=0
failed=

while :; do
  pending=
  for unit in multi-user.target "$@"; do
    case $(systemctl is-active "$unit" || true) in
      active) ;;
      failed)
        failed="$unit failed"
        break 2
        ;;
      *) pending=$unit ;;
    esac
  done
  [ -n "$pending" ] || break
  if [ "$waited" -ge "$timeout" ]; then
    failed="$pending is not active after $timeout seconds"
    break
  fi
  sleep 2
  waited=$((waited + 2))
done

trial=$(env_get losos_trial)

if [ -z "$failed" ]; then
  if [ "$booted" = "$trial" ]; then
    env_edit unset losos_trial losos_tries losos_fallback losos_failed
  fi
  [ "$(env_get losos_good)" = "$booted" ] || env_edit set losos_good="$booted"
  echo "Boot assessment: $booted passed the health gate and is known good."
  exit 0
fi

echo "Boot assessment: the health gate failed: $failed." >&2
if [ "$booted" = "$trial" ] && [ "$booted" != "$(env_get losos_failed)" ]; then
  echo "Boot assessment: $booted is still being tried; rebooting." >&2
  systemctl reboot --no-block
fi
exit 1
