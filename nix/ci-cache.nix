# `losos-ci-cache`, which gives a CI job a Nix cache of its own (ci/README.md).
{
  writeShellApplication,
  curl,
  losos-ghcr-cache,
}:
writeShellApplication {
  name = "losos-ci-cache";
  runtimeInputs = [
    curl
    losos-ghcr-cache
  ];
  text = builtins.readFile ./ci-cache.sh;
}
