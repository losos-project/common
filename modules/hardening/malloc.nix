# hardened_malloc through /etc/ld-nix.so.preload (options-malloc.nix).
{
  config,
  lib,
  pkgs,
  ...
}:

let
  cfg = config.losos.common.hardening.malloc;

  library = "${pkgs.graphene-hardened-malloc}/lib/libhardened_malloc.so";
in
{
  config = lib.mkIf cfg.enable (
    lib.mkMerge [
      {
        assertions = [
          {
            # A guard mapping sits between slabs, so a large heap needs far
            # more mappings than the kernel's 65530. NixOS raises it to
            # 1048576, upstream's recommendation.
            assertion = (config.boot.kernel.sysctl."vm.max_map_count" or 0) >= 1048576;
            message = "hardened_malloc needs vm.max_map_count of at least 1048576.";
          }
        ];
      }

      (lib.mkIf (cfg.preloadFrom == "nixos") {
        environment.memoryAllocator.provider = "graphene-hardened";
      })

      (lib.mkIf (cfg.preloadFrom == "package") {
        environment.etc."ld-nix.so.preload".text = ''
          ${library}
        '';
      })
    ]
  );
}
