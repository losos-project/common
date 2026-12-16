# The backup: stage, copy with restic, report, tidy.
stage="$dir/stage"
# The staging copy holds database dumps: it never outlives the run.
trap 'on_close; rm -rf "$stage"' EXIT

echo "backup: checking the repository"
if ! probe=$(restic cat config 2>&1 >/dev/null); then
  case "$probe" in
    *"Is there a repository"* | *"unable to open config file"* | *"config file does not exist"* | *"repository does not exist"*)
      echo "backup: first backup here, creating the repository"
      restic "${s3opts[@]}" init
      ;;
    *)
      echo "$probe" >&2
      exit 1
      ;;
  esac
fi

rm -rf "$stage"
mkdir -p "$stage"
on_prepare
# The directories copied, those that exist; `on_open` may add more.
paths=("$stage")
for p in "${copy_paths[@]}"; do
  if [ -e "$p" ]; then
    paths+=("$p")
  fi
done
on_open

exclude_args=()
for e in "${excludes[@]}"; do
  exclude_args+=(--exclude "$e")
done
echo "backup: copying ${#paths[@]} folders"
summary=$(restic "${s3opts[@]}" backup --json --quiet --tag "$tag" "${exclude_args[@]}" "${paths[@]}" |
  jq -c 'select(.message_type == "summary")')
on_close
rm -rf "$stage"

jq -n --argjson s "$summary" --arg now "$(date +%s)" \
  '{time: ($now | tonumber), snapshot: $s.snapshot_id,
    files: $s.total_files_processed, bytes: $s.total_bytes_processed}' \
  >"$dir/last.json.tmp"
mv "$dir/last.json.tmp" "$dir/last.json"
echo "backup: done, snapshot $(jq -r .snapshot_id <<<"$summary" | cut -c1-8)"

# Keep the last few. A failure here leaves the new snapshot safe. In a
# class that needs a thaw, only packs nothing uses are deleted.
tidy=()
if [ "$thaw" = 1 ]; then
  tidy+=(--max-repack-size 0)
fi
restic "${s3opts[@]}" forget --quiet --tag "$tag" --keep-last "$keep_last" --prune "${tidy[@]}" ||
  echo "backup: older backups could not be tidied away this time" >&2
