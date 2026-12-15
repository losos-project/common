# The try counter in a boot entry's file name, <name>+<left>[-<done>].efi,
# the scheme systemd-boot and systemd-sysupdate use. Sourced by the counter
# in the initrd, the bless and the health gate.

vendor=4a67b082-0a4c-41cf-b6c7-440b29bb8c4f
state=/run/losos-boot-assessment

# loader_variable NAME: a Boot Loader Interface variable as text, or nothing.
loader_variable() {
  local file=/sys/firmware/efi/efivars/$1-$vendor
  [ -r "$file" ] || return 1
  tail -c +5 "$file" | tr -d '\0'
}

# started_by_systemd_boot: systemd-boot counts and blesses by itself.
started_by_systemd_boot() {
  case $(loader_variable LoaderInfo || true) in
    systemd-boot*) return 0 ;;
  esac
  return 1
}

# counted_file DIR NAME: the counted file of NAME in DIR, if there is one.
counted_file() {
  local found
  for found in "$1/$2+"*.efi; do
    if [ -f "$found" ]; then
      printf '%s\n' "$found"
      return 0
    fi
  done
  return 1
}

# tries_left FILE: the first number after the last '+' in a file name.
tries_left() {
  local counter=${1##*+}
  counter=${counter%%.*}
  counter=${counter%%-*}
  case $counter in
    '' | *[!0-9]*) return 1 ;;
  esac
  printf '%s\n' "$((10#$counter))"
}

# spend_try FILE NAME: rename +L-D to +(L-1)-(D+1) and print what is left.
# Fails, renaming nothing, when no try was left.
spend_try() {
  local file=$1 name=$2 counter left made=0 next
  counter=${file##*/}
  counter=${counter#"$name"+}
  counter=${counter%.efi}
  left=$(tries_left "+$counter") || return 1
  if [ "$counter" != "${counter%%-*}" ]; then
    made=${counter#*-}
    case $made in
      '' | *[!0-9]*) return 1 ;;
    esac
    made=$((10#$made))
  fi
  [ "$left" -gt 0 ] || return 1
  next="${file%/*}/$name+$((left - 1))-$((made + 1)).efi"
  mv "$file" "$next"
  sync --file-system "$next"
  printf '%s\n' "$((left - 1))"
}

# run_menu ARGS...: the menu command, which may carry arguments of its own.
run_menu() {
  local -a command
  read -r -a command <<< "${BOOT_MENU_COMMAND:?}"
  "${command[@]}" "$@"
}
