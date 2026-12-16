# The proxy's nginx configuration: one named location per source, in
# order, each falling through to the next on a miss or an error, and a
# plain 404 at the end, which Nix reads as "not here" rather than as a
# broken substituter. Every location looks in the cache first under the
# same key, so a path kept from any source is a hit at the first.
{
  lib,
  pkgs,
  cfg,
  dir,
  sources,
  caBundle,
}:

let
  sourceLocation =
    i: s:
    let
      next = if i + 1 < lib.length sources then "@source${toString (i + 1)}" else "@miss";
    in
    ''
      location @source${toString i} {
        ${lib.optionalString s.peer ''
          # A request that already came from a peer is not passed on to
          # ours: two machines that name each other would loop.
          if ($http_x_losos_nix_cache_hop) { return 404; }
          proxy_set_header X-Losos-Nix-Cache-Hop 1;
        ''}
        # Through a variable, so nginx resolves the name per request.
        set $losos_source_host "${s.host}";
        proxy_pass ${s.scheme}://$losos_source_host${s.path}$uri;
        error_page 400 401 403 404 405 408 410 429 500 502 503 504 = ${next};
      }
    '';

  # Loopback always; the private ranges only with shareOnLan.
  access = ''
    allow 127.0.0.0/8;
    allow ::1;
    ${lib.optionalString cfg.shareOnLan ''
      ${lib.concatMapStrings (r: "deny ${r};\n") cfg.lanDeny}
      allow 10.0.0.0/8;
      allow 172.16.0.0/12;
      allow 192.168.0.0/16;
    ''}
    deny all;
  '';

  # Priority 10 puts the copy ahead of cache.nixos.org (40).
  cacheInfo = pkgs.writeText "nix-cache-info" ''
    StoreDir: /nix/store
    WantMassQuery: 1
    Priority: 10
  '';
in
''
  daemon off;
  worker_processes 2;
  pid /run/losos-nix-cache/nginx.pid;
  error_log stderr warn;

  events {
    worker_connections 512;
  }

  http {
    default_type application/octet-stream;
    sendfile on;
    tcp_nopush on;
    server_tokens off;

    # One journal line per request, hit or miss and from where:
    # `journalctl -t losos_nix_cache`.
    log_format losos '$remote_addr "$request" $status $body_bytes_sent '
                     'cache=$upstream_cache_status from=$upstream_addr '
                     'time=$request_time';
    access_log syslog:server=unix:/run/systemd/journal/dev-log,nohostname,tag=losos_nix_cache losos;

    client_body_temp_path ${dir}/tmp/client;
    proxy_temp_path ${dir}/tmp/proxy;
    fastcgi_temp_path ${dir}/tmp/fastcgi;
    uwsgi_temp_path ${dir}/tmp/uwsgi;
    scgi_temp_path ${dir}/tmp/scgi;

    resolver ${cfg.resolver} valid=300s;
    resolver_timeout 5s;

    # 32 MiB of keys hold about 250 000 entries; a path nobody asked for
    # in 30 days goes even below max_size.
    proxy_cache_path ${dir}/store levels=1:2 keys_zone=losos_nix:32m
      max_size=${cfg.maxSize} min_free=${cfg.minFree} inactive=30d
      use_temp_path=off;

    server {
      listen ${lib.optionalString (!cfg.shareOnLan) "127.0.0.1:"}${toString cfg.port};
      ${access}

      proxy_cache losos_nix;
      proxy_cache_key $uri;
      proxy_cache_valid 200 365d;
      # Store paths never change; the size cap decides, not upstreams.
      proxy_ignore_headers Cache-Control Expires Set-Cookie Vary X-Accel-Expires;
      proxy_hide_header Set-Cookie;
      # One download per path, however many requests wait for it.
      proxy_cache_lock on;
      proxy_cache_lock_age 600s;
      proxy_cache_lock_timeout 600s;
      proxy_cache_use_stale error timeout updating;
      proxy_intercept_errors on;
      recursive_error_pages on;

      proxy_http_version 1.1;
      proxy_set_header Connection "";
      proxy_ssl_server_name on;
      proxy_ssl_verify on;
      proxy_ssl_verify_depth 4;
      proxy_ssl_trusted_certificate ${caBundle};
      # Short to connect, so a peer that is off costs three seconds;
      # long to read, for a source that fetches a whole NAR first.
      proxy_connect_timeout 3s;
      proxy_send_timeout 60s;
      proxy_read_timeout 300s;

      add_header X-Losos-Nix-Cache $upstream_cache_status always;

      # A file rather than `return`, which runs before allow and deny.
      location = /nix-cache-info {
        default_type text/x-nix-cache-info;
        alias ${cacheInfo};
      }

      # What Nix asks a binary cache for, and nothing else.
      location ~ "^/(?:[0-9a-df-np-sv-z]{32}\.narinfo|nar/[0-9a-z][0-9a-z./_-]*)$" {
        root ${pkgs.emptyDirectory};
        try_files /.never @source0;
      }

      location / {
        return 404;
      }

      ${lib.concatStrings (lib.imap0 sourceLocation sources)}

      location @miss {
        return 404 "not in any cache\n";
      }
    }
  }
''
