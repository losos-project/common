# Spend one try of the UKI Limine started, from the initrd.
#
#   losos-boot-count            find the partition, spend a try, fix the menu
#   losos-boot-count --dir DIR  the same in DIR, a mounted ESP (checks.nix)
#
# Limine cannot rename a file, so this is the earliest point a try can be
# spent: before /usr is looked for and before the system starts. It needs
# only the partition the UKI is on. StubDevicePartUUID names it on UEFI,
# a kernel parameter can on a BIOS, and otherwise every ESP and XBOOTLDR
# partition is searched. limine.conf on those partitions follows the new
# name in the same run (menu.sh).

name=${BOOT_ENTRY_NAME:?}
parameter=${BOOT_PARTITION_PARAMETER:-}
esp_type=c12a7328-f81f-11d2-ba4b-00a0c93ec93b
xbootldr_type=bc13c2ff-59e6-4262-a352-b275fd6f7172
mkdir -p "$state"

# spend_in DIR: spend a try of the UKI in DIR/EFI/Linux; set old, new, left.
spend_in() {
  local file
  file=$(counted_file "$1/EFI/Linux" "$name") || return 1
  left=$(spend_try "$file" "$name") || return 1
  old=${file##*/}
  new=$(counted_file "$1/EFI/Linux" "$name") || return 1
  new=${new##*/}
  printf '%s\n' "$left" > "$state/left"
  echo "Spent one try of $name; $left left."
}

# follow_in DIR: point every limine.conf in DIR at the new name.
follow_in() {
  local conf
  while IFS= read -r conf; do
    rewrite_menu "$conf" "$old" "$new" "$left"
  done < <(limine_configs "$1")
}

if [ "${1:-}" = --dir ]; then
  spend_in "$2" || exit 0
  follow_in "$2"
  exit 0
fi

started_by_systemd_boot && exit 0

# The partition the boot came from, by its UUID, when anything says.
hint=$(loader_variable StubDevicePartUUID || loader_variable LoaderDevicePartUUID || true)
if [ -z "$hint" ] && [ -n "$parameter" ]; then
  read -r -a words < /proc/cmdline
  for word in "${words[@]}"; do
    case $word in
      "$parameter"=*) hint=${word#*=} ;;
    esac
  done
fi
hint=$(printf '%s' "$hint" | tr 'A-F' 'a-f')

# The ESP and XBOOTLDR partitions of the disk the hint is on, or of every
# disk when nothing says which.
disks=()
if [ -n "$hint" ] && udevadm wait --settle --timeout=90 "/dev/disk/by-partuuid/$hint"; then
  part=$(basename "$(readlink -f "/dev/disk/by-partuuid/$hint")")
  disks=("$(basename "$(readlink -f "/sys/class/block/$part/..")")")
else
  udevadm settle --timeout=90 || true
  for dir in /sys/class/block/*; do
    [ -e "$dir/partition" ] || disks+=("$(basename "$dir")")
  done
fi
parts=()
for disk in "${disks[@]}"; do
  for dir in /sys/class/block/"$disk"/"$disk"*; do
    [ -e "$dir/partition" ] || continue
    type=$(udevadm info --query=property --property=ID_PART_ENTRY_TYPE --value "/dev/${dir##*/}" || true)
    case $type in
      "$esp_type" | "$xbootldr_type") parts+=("/dev/${dir##*/}") ;;
    esac
  done
done

mnt=$state/mnt
mkdir -p "$mnt"
trap 'umount "$mnt" 2>/dev/null || true' EXIT
mounted() {
  mount -t vfat -o "$2,nodev,nosuid,noexec,umask=0077" "$1" "$mnt"
}

# Read-only first: an uncounted boot, the usual one, writes nothing.
spent=
for part in "${parts[@]}"; do
  mounted "$part" ro || continue
  if counted_file "$mnt/EFI/Linux" "$name" > /dev/null \
    && mount -o remount,rw "$mnt" && spend_in "$mnt"; then
    spent=$part
  fi
  umount "$mnt"
  [ -z "$spent" ] || break
done
[ -n "$spent" ] || exit 0

# The menu may be on another partition of the disk than the UKI.
for part in "${parts[@]}"; do
  mounted "$part" rw || continue
  follow_in "$mnt"
  umount "$mnt"
done
