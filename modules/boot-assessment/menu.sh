# Limine's menu names files, so a renamed UKI needs the menu changed in the
# same boot. In the initrd that is done here, in bash alone, since the
# initrd carries no closure of a program beyond its own binaries: every
# mention of the old file name becomes the new one, and when the entry has
# no try left its entries move behind the others, so the next start is the
# older UKI's. The program in limine.menuCommand writes the whole menu again
# from userspace.

# limine_configs DIR: every limine.conf up to two directories down.
limine_configs() {
  local conf
  for conf in "$1/limine.conf" "$1"/*/limine.conf "$1"/*/*/limine.conf; do
    [ -f "$conf" ] && printf '%s\n' "$conf"
  done
  return 0
}

# rewrite_menu CONF OLD NEW LEFT
rewrite_menu() {
  local conf=$1 old=$2 new=$3 left=$4 line
  local head='' block='' kept='' spent='' entries=0
  while IFS= read -r line || [ -n "$line" ]; do
    line=${line//"$old"/"$new"}
    if [[ $line == /* ]]; then
      menu_flush
      entries=1
    fi
    if [ "$entries" = 0 ]; then
      head+=$line$'\n'
    else
      block+=$line$'\n'
    fi
  done < "$conf"
  menu_flush
  printf '%s%s%s' "$head" "$kept" "$spent" > "$conf.new"
  sync --data "$conf.new"
  mv -f "$conf.new" "$conf"
}

# menu_flush: file the entry read so far, by rewrite_menu's variables.
menu_flush() {
  [ -n "$block" ] || return 0
  if [ "$left" = 0 ] && [[ $block == *"$new"* ]]; then
    spent+=$block
  else
    kept+=$block
  fi
  block=''
}
