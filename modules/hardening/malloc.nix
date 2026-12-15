# hardened_malloc through /etc/ld-nix.so.preload (options-malloc.nix).
{
  config,
  lib,
  pkgs,
  ...
}:

let
  cfg = config.losos.common.hardening.malloc;

  package =
    if cfg.deviceKernel then
      pkgs.graphene-hardened-malloc.overrideAttrs (old: {
        pname = "graphene-hardened-malloc-39bit";
        # 2 x 512 MiB per size class (half of it guard space), 49 size
        # classes, 1 arena: 49 GiB of a 39-bit address space's 512 GiB,
        # where the default's 4 arenas of 32 GiB need 12 TiB. Allocations
        # over 128 KiB are mapped on their own, outside these regions.
        makeFlags = (old.makeFlags or [ ]) ++ [
          "CONFIG_CLASS_REGION_SIZE=536870912"
          "CONFIG_N_ARENA=1"
        ];
      })
    else
      pkgs.graphene-hardened-malloc;

  library = "${package}/lib/libhardened_malloc.so";

  # Where the initrd records whether the system preloads it; /run survives
  # the switch to the system.
  decided = "/run/losos/ld-nix.so.preload";

  # A program with the library preloaded reserves its regions as it loads,
  # then allocates and frees. A kernel without the room, or with pages of
  # another size, kills it.
  trial = pkgs.writeShellScript "losos-allocator-trial" ''
    ${pkgs.coreutils}/bin/mkdir -p ${dirOf decided}
    if LD_PRELOAD=${library} ${pkgs.coreutils}/bin/sort --version > /dev/null; then
      echo ${library} > ${decided}
      echo "hardened_malloc runs on this kernel; every process gets it."
    else
      : > ${decided}
      echo "hardened_malloc failed on this kernel; processes keep glibc's malloc." >&2
    fi
  '';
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
          {
            assertion = cfg.deviceKernel -> cfg.preloadFrom == "package";
            message = "losos.common.hardening.malloc.deviceKernel needs preloadFrom = \"package\".";
          }
        ];
      }

      (lib.mkIf (cfg.preloadFrom == "nixos") {
        environment.memoryAllocator.provider = "graphene-hardened";
      })

      (lib.mkIf (cfg.preloadFrom == "package") {
        environment.etc."ld-nix.so.preload" =
          if cfg.deviceKernel then
            { source = decided; }
          else
            {
              text = ''
                ${library}
              '';
            };
      })

      (lib.mkIf cfg.deviceKernel {
        # Before the switch to the system, so its PID 1 is the first process
        # the preload reaches. A glibc that finds the file empty or missing
        # preloads nothing.
        boot.initrd.systemd = {
          # The initrd carries only what is listed and what its ELF files link.
          storePaths = [
            trial
            pkgs.runtimeShell
            library
            "${pkgs.coreutils}/bin/mkdir"
            "${pkgs.coreutils}/bin/sort"
          ];
          services.losos-allocator-trial = {
            description = "Try hardened_malloc on this kernel";
            wantedBy = [ "initrd.target" ];
            before = [
              "initrd.target"
              "initrd-switch-root.target"
            ];
            unitConfig.DefaultDependencies = false;
            serviceConfig = {
              Type = "oneshot";
              RemainAfterExit = true;
              ExecStart = trial;
            };
          };
        };
      })
    ]
  );
}
