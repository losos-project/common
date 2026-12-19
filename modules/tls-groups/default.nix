# The key exchanges every TLS listener of a system's nginx offers, under
# losos.common.tlsGroups.
#
# X25519MLKEM768 first: the hybrid of X25519 and ML-KEM-768 (FIPS 203) that
# Chrome, Firefox, Safari, curl on OpenSSL 3.5 and rustls on aws-lc-rs all
# send. A recording of today's traffic stays closed even to someone who
# later has a quantum computer, as long as either half holds. X25519 and
# the two NIST curves stay behind it for clients that have not moved yet.
#
# OpenSSL 3.5 and newer already put the hybrid first by default. Writing it
# down here keeps a different TLS library under nginx, or a hardening
# profile copied in later, from dropping it. One directive in each context
# covers every server in it: HTTP vhosts, QUIC listeners and stream
# listeners.
{
  key = "losos-common-tls-groups";
  _file = ./default.nix;
  imports = [
    ./options.nix
    ./nginx.nix
  ];
}
