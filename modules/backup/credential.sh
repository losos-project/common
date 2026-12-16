# Shared by both scripts: the bucket's settings out of the job's
# credential, only the names in `variables`, then restic's S3 options.
umask 077
# A job has no HOME, and restic wants a cache directory.
export RESTIC_CACHE_DIR="$dir/cache"
declare -A allowed
for v in "${variables[@]}"; do allowed[$v]=1; done
while IFS='=' read -r k v; do
  if [ -n "${allowed[$k]:-}" ]; then
    export "$k=$v"
  fi
done <"${CREDENTIALS_DIRECTORY:?no credentials}/$credential"
on_credential
# Only the data packs take the class; restic keeps its metadata in
# Standard, so opening the repository and checking a password stay instant.
s3opts=()
if [ -n "${LOSOS_S3_STORAGE_CLASS:-}" ]; then
  s3opts+=(-o "s3.storage-class=$LOSOS_S3_STORAGE_CLASS")
fi
thaw=${LOSOS_S3_THAW:-0}
