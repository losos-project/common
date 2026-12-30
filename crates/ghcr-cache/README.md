# losos-ghcr-cache

A Nix binary cache that reads signed store paths from a container registry
such as GHCR. Each store path is one OCI artifact, tagged with its store
hash, whose layers are the narinfo and the NAR. The proxy stores nothing on
disk and keeps small answers in memory for a while.

```sh
LOSOS_GHCR_CACHE=ghcr.io/owner/name/nix-cache losos-ghcr-cache
```

Nix checks the signatures as it does with any other cache, so the public key
of whoever published the paths goes into `trusted-public-keys`. The registry's
repository has to be readable without an account.

## Settings

| Variable | Default | Meaning |
| -------- | ------- | ------- |
| `LOSOS_GHCR_CACHE` | none, required | The repository that holds the paths |
| `LOSOS_GHCR_CACHE_HOST`, `LOSOS_GHCR_CACHE_PORT` | `127.0.0.1`, `8787` | Where it listens, unless systemd passes a socket |
| `LOSOS_GHCR_CACHE_REDIRECT` | `0` | `1` answers a download with an address in the registry's storage instead of passing the bytes through |
| `LOSOS_GHCR_CACHE_PRIORITY` | `45` | `Priority` in `nix-cache-info`; Nix asks the lowest first, and `cache.nixos.org` says 40 |
| `LOSOS_GHCR_CACHE_PAGE` | none | A folder of built files to serve at `/stats` |
| `LOSOS_GHCR_CACHE_UPSTREAM_URL` | `https://cache.nixos.org` | Asked in the background whether it has a path this cache lacks, for the totals only |
| `LOSOS_GHCR_CACHE_REGISTRY_URL` | the repository's host | Another address for the registry |
| `LOSOS_GHCR_CACHE_REGISTRY_TIMEOUT` | `10` | Seconds one question to the registry may take |
| `LOSOS_GHCR_CACHE_MAX_LOOKUPS` | `32` | Questions to the registry at once |
| `LOSOS_GHCR_CACHE_ABSENT_SECONDS` | `300` | How long a missing path is remembered |
| `LOSOS_GHCR_CACHE_KEEPALIVE_URL` | none, off | This proxy's own public address, such as `https://cache.example/stats.json`, asked every 10 minutes so that a host which stops idle services keeps it running |
| `LOSOS_GHCR_CACHE_KEEPALIVE_HOURS` | `0-24` | The hours of the day to ask in, in UTC: `7-19`, or `22-2` over midnight. A service that has already stopped cannot ask, so its first visitor still starts it |
| `LOSOS_GHCR_CACHE_STORE_URL` | none | A key-value store such as Valkey or Redis, `redis://:password@host:6379`, that keeps the totals and the last hour while the proxy is stopped |
| `LOSOS_GHCR_CACHE_POSTGRES_URL` | none | A Postgres that has a copy of the totals, `postgresql://user:password@host/database?sslmode=require`, for a store that keeps its data in memory only. Without `sslmode=require` a server that offers no TLS gets the password in the clear |
| `LOSOS_GHCR_CACHE_LIST_URL` | none | A Postgres that lists what the releases install, in the same form. The proxy reads it when it starts and finds those paths without asking the registry |
| `LOSOS_GHCR_CACHE_STORE_DIR`, `LOSOS_GHCR_CACHE_WANT_MASS_QUERY` | `/nix/store`, `1` | The other two lines of `nix-cache-info` |
| `LOSOS_GHCR_CACHE_SERVER_VERSION` | `LosOS-GHCR-Cache/2` | The `Server` header |

`/stats.json` has the totals and `since`, the time in seconds since 1970 they
began: the start, or earlier when a store keeps them. They are saved every
minute and when the proxy is stopped, so a crash loses a minute at most. When
the store loses its data, the running proxy writes the totals back. The proxy
works the same while the store does not answer. Its keys begin with
`losos-ghcr-cache:` and the repository's name, so several proxies can share
one store.

The copy in Postgres is written when the proxy starts, once an hour and when
it is stopped, and only if something was counted, so that a hosted Postgres
which sleeps when nobody asks stays asleep. It is read only when the proxy
starts and finds the store empty. The table is `losos_ghcr_cache_totals`, and
the last hour's chart is not in it.

## The list of the releases

The first lookup of a path takes two questions to the registry, and a proxy
that has just started knows none. `losos-ghcr-cache-list` writes what a
release installs into a Postgres, with the narinfo and the address of each
path the registry holds:

```sh
nix path-info --recursive --json --json-format 1 ./result \
  | LOSOS_GHCR_CACHE=ghcr.io/owner/name/nix-cache \
    LOSOS_GHCR_CACHE_LIST_URL=postgresql://… losos-ghcr-cache-list v1.2.3
```

Run it after the paths are published; a second run for the same release
replaces the first. With the same setting, the proxy reads the three newest
releases when it starts and every six hours, and answers from memory. The
database is never asked while a client waits. A path that is not on the list
is looked up in the registry, and so is every path while the database does
not answer. The table is `losos_ghcr_cache_paths`. The list has no files: the
registry keeps them.

A path the registry does not
hold is a 404. When the registry does not answer, the proxy says 503 and Nix
asks again.

The rules are in [`ghcr-cache-core`](../ghcr-cache-core), which has no std;
this crate adds the sockets, the clock and the environment.
