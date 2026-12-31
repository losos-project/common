# Gives this CI job its own Nix cache: losos-ghcr-cache on the job's own
# machine, reading what CI put into a container registry.
#
#   losos-ci-cache REPOSITORY FLAKE.NIX
#
# REPOSITORY holds the paths, such as ghcr.io/owner/name/nix-cache, and has to
# be readable without an account. The keys are those FLAKE.NIX names in
# nixConfig.extra-trusted-public-keys. The caches it names there are for
# people's computers, so Nix no longer takes a flake's settings after this.
#
# When the cache does not start, this warns and changes nothing, and Nix asks
# the caches the flake names.
[ $# = 2 ] || { echo "usage: losos-ci-cache REPOSITORY FLAKE.NIX" >&2; exit 2; }

# A release can build an older commit, whose flake names no keys yet.
if ! keys=$(nix eval --raw --file "$2" nixConfig.extra-trusted-public-keys --apply toString); then
  echo "::warning::$2 names no public keys, so this job gets no Nix cache of its own."
  exit 0
fi
address=127.0.0.1:8787
log=${TMPDIR:-/tmp}/losos-ci-cache.log
# A download comes from the registry's storage and not through the program.
LOSOS_GHCR_CACHE=$1 LOSOS_GHCR_CACHE_REDIRECT=1 nohup losos-ghcr-cache > "$log" 2>&1 &

for _ in $(seq 50); do
  if curl --silent --fail --output /dev/null "http://$address/nix-cache-info"; then
    {
      echo "accept-flake-config = false"
      echo "extra-substituters = http://$address"
      echo "extra-trusted-public-keys = $keys"
    } >> /etc/nix/nix.conf
    echo "losos-ci-cache: $1 at http://$address"
    exit 0
  fi
  sleep 0.2
done
cat "$log"
echo "::warning::The job's own Nix cache did not start. Nix asks the caches the flake names."
