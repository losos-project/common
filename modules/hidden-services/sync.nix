# losos-hidden-sync: the list of services in, Tor's and i2pd's files and
# the addresses out. `tor` and `i2p` say which daemons are on; `hops` is
# the I2P tunnel length, null for i2pd's default.
#
# An I2P address: the keys file starts with the destination, 387 bytes plus
# the certificate's payload, whose length is the big-endian 16-bit number at
# bytes 385 and 386; the address is the SHA-256 of the destination in
# lowercase base32 without padding, plus `.b32.i2p`.
{
  lib,
  pkgs,
  tor,
  i2p,
  hops,
}:

pkgs.writeShellApplication {
  name = "losos-hidden-sync";
  runtimeInputs = [
    pkgs.coreutils
    pkgs.diffutils
    pkgs.gawk
    pkgs.gnugrep
    pkgs.jq
    pkgs.systemd
  ];
  text = ''
    services="$1"
    # The places, overridable only so a check can run this in a sandbox.
    state=''${LOSOS_HIDDEN_STATE:-/var/lib/losos-hidden}
    torKeys=''${LOSOS_HIDDEN_TOR_KEYS:-/var/lib/tor/onion}
    read -ra i2pKeys <<<"''${LOSOS_HIDDEN_I2P_KEYS:-/var/lib/i2pd /var/lib/private/i2pd}"
    install -d -m 0755 "$state" "$state/tor" "$state/i2pd"

    # Anything that is not a plain name and two ports is dropped: every id
    # lands in a file name and a config line.
    list=$(jq -c '[.[]? | select(
        (.id | type) == "string"
        and (.id | test("^[a-z0-9]([a-z0-9.-]{0,62}[a-z0-9])?$"))
        and ([.http, .https] | all(type == "number" and . == floor and . > 0 and . < 65536))
      )] | unique_by(.id)' "$services" 2>/dev/null || echo '[]')

    # Write $2 to $1 when it differs; succeed only when it changed.
    put() {
      local tmp
      tmp=$(mktemp "$1.XXXXXX")
      printf '%s' "$2" > "$tmp"
      chmod 0644 "$tmp"
      if cmp -s "$tmp" "$1"; then
        rm -f "$tmp"
        return 1
      fi
      mv "$tmp" "$1"
    }

    # --no-block: the daemons are ordered after this unit, so a reload job
    # waits for it to finish, and it would wait for the reload.
    reload() {
      if systemctl -q is-active "$1" 2>/dev/null; then
        systemctl reload --no-block "$1" || true
      fi
    }

    ${lib.optionalString tor ''
      torconf=$(jq -r '.[] |
        "HiddenServiceDir /var/lib/tor/onion/losos-\(.id)\n"
        + "HiddenServicePort 80 127.0.0.1:\(.http)\n"
        + "HiddenServicePort 443 127.0.0.1:\(.https)"' <<<"$list")
      if put "$state/tor/services.conf" "$(printf '# Written by losos-hidden-sync.\n%s\n' "$torconf")"; then
        reload tor.service
      fi
    ''}
    ${lib.optionalString i2p ''
      tunnel() {
        printf '[losos-%s-%s]\ntype = server\nhost = 127.0.0.1\nport = %s\ninport = %s\nkeys = losos-%s.dat\n' \
          "$1" "$2" "$3" "$4" "$1"
        ${lib.optionalString (hops != null) ''
          printf 'inbound.length = ${toString hops}\noutbound.length = ${toString hops}\n'
        ''}
      }
      i2pconf="# Written by losos-hidden-sync."
      while read -r id http https; do
        i2pconf+=$'\n\n'"$(tunnel "$id" http "$http" 80)"
        i2pconf+=$'\n\n'"$(tunnel "$id" https "$https" 443)"
      done < <(jq -r '.[] | "\(.id) \(.http) \(.https)"' <<<"$list")
      if put "$state/i2pd/services.conf" "$i2pconf"; then
        reload i2pd.service
      fi
    ''}

    b32() {
      local len hex
      len=$(od -An -tu1 -j385 -N2 "$1" | awk 'NF == 2 { print $1 * 256 + $2 }')
      [ -n "$len" ] || return 1
      hex=$(head -c $((387 + len)) "$1" | sha256sum | cut -c1-64)
      printf '%s' "$hex" | tr '[:lower:]' '[:upper:]' | basenc --base16 -d | basenc --base32 -w0 | tr -d '=' | tr '[:upper:]' '[:lower:]'
    }

    out='{}'
    while read -r id; do
      [ -n "$id" ] || continue
      onion=""
      i2p=""
      ${lib.optionalString tor ''
        f=$torKeys/losos-$id/hostname
        if [ -s "$f" ]; then
          onion=$(head -c 128 "$f" | tr -d '\n')
          printf '%s' "$onion" | grep -Eqx '[a-z2-7]{56}\.onion' || onion=""
        fi
      ''}
      ${lib.optionalString i2p ''
        for dir in "''${i2pKeys[@]}"; do
          k=$dir/losos-$id.dat
          if [ -s "$k" ]; then
            i2p="$(b32 "$k" || true).b32.i2p"
            printf '%s' "$i2p" | grep -Eqx '[a-z2-7]{52}\.b32\.i2p' || i2p=""
            break
          fi
        done
      ''}
      out=$(jq -c --arg id "$id" --arg tor "$onion" --arg i2p "$i2p" \
        '. + {($id): {tor: (if $tor == "" then null else $tor end), i2p: (if $i2p == "" then null else $i2p end)}}' <<<"$out")
    done < <(jq -r '.[].id' <<<"$list")
    if put "$state/addresses.json" "$(jq -S . <<<"$out")"; then
      echo "addresses: $out"
    fi
  '';
}
