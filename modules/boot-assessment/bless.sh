# Mark the UKI Limine started as good, as systemd-bless-boot does for
# systemd-boot: once boot-complete.target is reached, the try counter
# leaves its file name and the menu is rewritten.
#
#   losos-boot-bless            on the ESP and $BOOT that bootctl reports
#   losos-boot-bless --dir DIR  in DIR/EFI/Linux (checks.nix)

name=${BOOT_ENTRY_NAME:?}

if [ "${1:-}" = --dir ]; then
  esp=$2
  boot=$2
else
  started_by_systemd_boot && exit 0
  esp=$(bootctl --print-esp-path)
  boot=$(bootctl --print-boot-path 2>/dev/null || printf '%s' "$esp")
fi

for dir in "$boot" "$esp"; do
  # Either can be an automount; looking inside mounts it.
  ls "$dir/EFI" > /dev/null 2>&1 || continue
  file=$(counted_file "$dir/EFI/Linux" "$name") || continue
  mv "$file" "$dir/EFI/Linux/$name.efi"
  sync --file-system "$dir/EFI/Linux/$name.efi"
  echo "Marked $name.efi as good."
  [ -z "${BOOT_MENU_COMMAND:-}" ] || run_menu --esp "$esp"
  exit 0
done
