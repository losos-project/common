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
| `LOSOS_GHCR_CACHE_LIST_URL` | none | A Postgres that lists what the releases install, in the same form. The proxy reads it when it starts and finds those paths without asking the registry. It also lists there every path it looked up itself |
| `LOSOS_GHCR_CACHE_LIST_STORE_URL` | none | A key-value store in front of that Postgres, in the form of `LOSOS_GHCR_CACHE_STORE_URL`. It has the known paths for six hours, so that a proxy that starts again does not wake the database |
| `LOSOS_GHCR_CACHE_BUCKET_URL` | none | An S3-compatible bucket for the NARs asked for most and for a copy of the store, `https://key-id:secret@host/bucket?region=eu-central-1`. It needs `LOSOS_GHCR_CACHE_STORE_URL` too, and `LOSOS_GHCR_CACHE_REDIRECT` for the links below |
| `LOSOS_GHCR_CACHE_BUCKET_MONTH_MB` | `4000` | Megabytes of NARs that may leave the bucket in a calendar month |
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

## The paths looked up

With `LOSOS_GHCR_CACHE_LIST_URL` the proxy also lists what it had to ask the
registry for, in `losos_ghcr_cache_seen`, so that the table fills without a
release and a new proxy knows those paths at once. It writes at most once a
minute, only when there is something new, and only once an hour after it kept
the database awake for ten hours of a day: a free hosted Postgres often has
about 400 hours a month. It reads the newest 12,000 back, and a path that the
registry was not asked for in 60 days goes.

## A store in front of the database

A hosted proxy that stops when nobody asks starts many times a day, and each
start would wake the database. With `LOSOS_GHCR_CACHE_LIST_STORE_URL` the
proxy puts the paths it knows into a key-value store after it read the
database, for six hours, and adds new ones within a minute. A proxy that
finds them there asks the database only six hours later. When the store has
none or does not answer, the database is read as before.

The one key is `losos:paths:` and the repository's name, and it takes at most
4 MB. Proxies of several projects, and other programs, can therefore share
the store, each with a database of its own behind it. The store is not
trusted: Nix checks the signature of every path.

## Downloads

With `LOSOS_GHCR_CACHE_REDIRECT=1` a download is answered with a signed link
into the registry's storage. Nix asks for the NAR soon after the narinfo, so
the proxy fetches the link as soon as it has served the narinfo and keeps it
until a minute before it ends.

It also counts the downloads of each NAR, and halves the counts every day.
With a bucket, it chooses every ten minutes the NARs of up to 1 MB that were
asked for more than once, the smallest first, until their downloads would use
up a day's share of the month's traffic. It copies them to the bucket one at a
time. A download goes to the bucket when no link is at hand, so nobody waits
for the registry. It stops when the traffic of the month so far is used up,
when 4 GB are stored, or when the bucket answers with an error, and the
registry's storage serves everything again.

The keys the proxy has in the store are copied to the bucket every minute, as
`clone/totals`, `clone/hour`, `clone/demand` and `clone/traffic`, each only
when it changed. A proxy that starts and finds no totals in the store writes
them back from there. Keys of other programs in the same store are not
copied.

## Answers

A path the registry does not hold is a 404. When the registry does not
answer, the proxy says 503 and Nix asks again.

The rules are in [`ghcr-cache-core`](../ghcr-cache-core), which has no std;
this crate adds the sockets, the clock and the environment.
