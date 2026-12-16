# The restore: fetch the latest snapshot, stop the units, put everything
# back, start the units again.
out="$dir/restore"
# The staging folder as the backup left it, inside the restored tree.
staged="$out$dir/stage"

stopped=()
start_units() {
  if [ "${#stopped[@]}" -gt 0 ]; then
    echo "restore: starting what was stopped"
    systemctl start "${stopped[@]}" || true
    stopped=()
  fi
}
cleanup() {
  on_close
  start_units
  rm -rf "$out"
}
trap cleanup EXIT

rm -rf "$out"
mkdir -p "$out"
if [ "$thaw" = 1 ]; then
  # Glacier Flexible Retrieval and Deep Archive: ask AWS to thaw each pack
  # at its Standard tier and wait, hours rather than minutes.
  export RESTIC_FEATURES=s3-restore
  s3opts+=(-o s3.enable-restore=true -o s3.restore-timeout=48h)
  echo "restore: asking AWS to thaw the backup; this takes hours"
fi
echo "restore: fetching the latest backup"
restic "${s3opts[@]}" restore latest --tag "$tag" --target "$out"

echo "restore: stopping what writes"
for unit in "${stop_units[@]}"; do
  if systemctl is-active --quiet "$unit"; then
    systemctl stop "$unit" || true
    stopped+=("$unit")
  fi
done
on_stopped

for p in "${copy_paths[@]}"; do
  if [ -d "$out$p" ]; then
    echo "restore: putting back $p"
    mkdir -p "$p"
    rsync -aHAX --numeric-ids --delete "$out$p/" "$p/"
  elif [ -e "$out$p" ]; then
    echo "restore: putting back $p"
    mkdir -p "$(dirname "$p")"
    cp -a "$out$p" "$p"
  fi
done
on_open
on_put_back
echo "restore: done"
