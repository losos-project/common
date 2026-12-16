# The wipe itself. service.nix puts the options above this as shell
# variables: persist, marker, sweep_root, keep_paths, walk_paths,
# empty_dirs, remove_paths, repositories, committer_name, committer_email,
# commit_message and fill.

echo "wipe: deleting the owner's data"
failed=0
declare -A keep walk
for p in "${keep_paths[@]}"; do keep[$p]=1; done
for p in "${walk_paths[@]}"; do walk[$p]=1; done

remove() {
  if ! rm -rf --one-file-system "$1"; then
    echo "wipe: could not delete $1" >&2
    failed=1
  fi
}

# Everything under $sweep_root/$1 that is not kept.
sweep() {
  local base="$sweep_root${1:+/$1}" entry rel
  for entry in "$base"/* "$base"/.[!.]* "$base"/..?*; do
    [ -e "$entry" ] || [ -L "$entry" ] || continue
    rel=${entry#"$sweep_root"/}
    if [ -n "${keep[$rel]:-}" ]; then
      continue
    elif [ -n "${walk[$rel]:-}" ] && [ -d "$entry" ] && [ ! -L "$entry" ]; then
      sweep "$rel"
    else
      remove "$entry"
    fi
  done
}
if [ -d "$sweep_root" ]; then
  sweep ""
fi

for p in "${remove_paths[@]}"; do
  remove "$p"
done
for d in "${empty_dirs[@]}"; do
  if [ -d "$d" ]; then
    find "$d" -mindepth 1 -maxdepth 1 -exec rm -rf --one-file-system {} + || failed=1
  fi
done

export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
for repo in "${repositories[@]}"; do
  [ -d "$repo/.git" ] || continue
  echo "wipe: starting $repo's history again"
  remove "$repo/.git"
  if ! (
    cd "$repo"
    git init -q
    git add -A
    git -c user.email="$committer_email" -c user.name="$committer_name" commit -qm "$commit_message"
  ); then
    echo "wipe: could not start $repo's history again" >&2
    failed=1
  fi
done

# rm frees blocks but leaves what was in them. Filling every free block
# once overwrites them; the fill goes before the marker, so it is redone if
# the boot is cut short.
if [ "$fill" = 1 ]; then
  echo "wipe: overwriting the free space"
  filler="$persist/.losos-factory-wipe-fill"
  # ext4 hands out a freed block only once the journal has committed its
  # release, so the deletions above are synced first.
  sync -f "$persist"
  # ext4 also keeps a few thousand clusters back from every writer, root
  # included; let the fill have them too for the moment it runs.
  held=""
  knob=""
  if src=$(findmnt -no SOURCE "$persist") && dev=$(realpath "$src"); then
    knob=/sys/fs/ext4/$(basename "$dev")/reserved_clusters
    if [ -w "$knob" ] && held=$(cat "$knob"); then
      echo 0 >"$knob" || held=""
    fi
  fi
  # Direct writes: through the page cache, the pages still unwritten when
  # the disk runs full are dropped by the rm, and so are their blocks.
  dd if=/dev/zero of="$filler" bs=4M oflag=direct status=none 2>/dev/null || true
  sync "$filler" || true
  rm -f "$filler"
  if [ -n "$held" ]; then
    echo "$held" >"$knob" || true
  fi
fi

sync
if [ "$failed" != 0 ]; then
  echo "wipe: some data could not be deleted; the next boot tries again" >&2
  exit 1
fi
# Last, so an interrupted wipe runs again on the next boot.
rm -f "$marker"
sync
echo "wipe: done; the system starts as on its first boot"
