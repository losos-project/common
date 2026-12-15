# The test of arm.sh and health.sh, run by checks.nix as
#   bash programs-test.sh SOURCES
# with losos-boot-arm and grub-editenv on PATH. health.sh runs from its
# source, against a systemctl that answers from files.
set -euo pipefail
sources=${1:?}
work=$(mktemp -d)
cd "$work"

mkdir -p boot/grub systems bin
for name in aaa-system-1 bbb-system-2 bbb-special ccc-system-3 ddd-system-4; do
  mkdir "systems/$name"
done
entry() { printf 'menuentry "%s" --class nixos {\n  linux /kernels/k init=/nix/store/%s/init loglevel=4\n  initrd /kernels/i\n}\n\n' "$1" "$2"; }
{
  printf 'function savedefault {\n    save_env saved_entry\n    }\n\n'
  entry "NixOS" ccc-system-3
  printf 'submenu "NixOS - All configurations" --class submenu {\n'
  entry "NixOS - Configuration 3" ccc-system-3
  printf 'submenu "NixOS - Configuration 2" --class submenu {\n'
  entry "NixOS - Default" bbb-system-2
  entry "NixOS - special" bbb-special
  printf '}\n'
  entry "NixOS - Configuration 1" aaa-system-1
  printf '}\n'
} > boot/grub/grub.cfg

export BOOT_GRUBENV="$PWD/boot/grub/grubenv" BOOT_GRUB_CFG="$PWD/boot/grub/grub.cfg" BOOT_TRIES=2
get() { grub-editenv "$BOOT_GRUBENV" list | sed -n "s/^$1=//p"; }
set_env() { grub-editenv "$BOOT_GRUBENV" set "$@"; }
is() { [ "$(get "$1")" = "$2" ] || { echo "$1 is '$(get "$1")', not '$2'" >&2; exit 1; }; }
arm() { losos-boot-arm "systems/$1"; }
fails() { if "$@"; then echo "did not fail: $*" >&2; exit 1; fi; }

# With nothing known good there is nothing to fall back to: no count.
arm ccc-system-3 2>&1 | grep -q 'is not counted'
is losos_trial ""
is losos_tries ""

set_env losos_good=aaa-system-1
arm ccc-system-3 | grep -q '2 tries before entry 1>2'
is losos_trial ccc-system-3
is losos_tries 2
is losos_fallback "1>2"

# Installing the same system again keeps the count it has.
set_env losos_tries=1
arm ccc-system-3 > /dev/null
is losos_tries 1

# One that ran out of tries gets none back.
set_env losos_failed=ccc-system-3
arm ccc-system-3 > /dev/null
is losos_tries 0

# A fallback inside a nested submenu.
set_env losos_good=bbb-special
arm ccc-system-3 > /dev/null
is losos_fallback "1>1>1"

# Installing the known good system ends the trial.
arm bbb-special | grep -q 'is known good'
is losos_trial ""
is losos_fallback ""

# The health gate, with a systemctl that reads the files failing and
# pending, and records a reboot.
echo "#!$BASH" > bin/systemctl
cat >> bin/systemctl <<'STUB'
case $1 in
  is-active)
    if grep -qx "$2" failing 2>/dev/null; then echo failed; exit 3; fi
    if grep -qx "$2" pending 2>/dev/null; then echo activating; exit 3; fi
    echo active
    ;;
  reboot) touch rebooted ;;
esac
STUB
chmod +x bin/systemctl
cat "$sources/grubenv.sh" "$sources/health.sh" > health
health() {
  rm -f rebooted
  BOOTED="systems/$1" BOOT_HEALTH_TIMEOUT=0 PATH="$PWD/bin:$PATH" bash health web.service
}

set_env losos_good=aaa-system-1 losos_trial=ddd-system-4 losos_tries=1 losos_fallback="1>2"
health ddd-system-4 | grep -q 'is known good'
is losos_good ddd-system-4
is losos_trial ""
is losos_tries ""

# A trial that fails reboots to spend the next try.
set_env losos_good=aaa-system-1 losos_trial=ddd-system-4 losos_tries=1 losos_fallback="1>2"
echo web.service > failing
fails health ddd-system-4 2> log
grep -q 'web.service failed' log
[ -e rebooted ]
is losos_good aaa-system-1

# The fallback, or a trial GRUB has given up on, does not reboot.
fails health aaa-system-1 2> /dev/null
[ ! -e rebooted ]
set_env losos_failed=ddd-system-4
fails health ddd-system-4 2> /dev/null
[ ! -e rebooted ]

# A unit that never becomes active fails the gate when time runs out.
rm failing
echo web.service > pending
fails health aaa-system-1 2> log
grep -q 'web.service is not active after 0 seconds' log

echo "boot assessment programs: all cases passed"
