# GRUB's environment block, through grub-editenv. BOOT_GRUBENV names one
# file per boot path, separated by spaces: the first is read, all are
# written, and a missing one is created.
read -r -a grubenvs <<< "${BOOT_GRUBENV:?}"

env_get() {
  [ -e "${grubenvs[0]}" ] || return 0
  grub-editenv "${grubenvs[0]}" list | sed -n "s/^$1=//p"
}

env_edit() {
  local file
  for file in "${grubenvs[@]}"; do
    [ -e "$file" ] || grub-editenv "$file" create
    grub-editenv "$file" "$@"
  done
}

# The name of a system's store path, which is what grubenv records.
system_name() {
  basename "$(readlink -f "$1")"
}
