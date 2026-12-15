# hardened_malloc's options. The module is malloc.nix.
{ lib, ... }:

{
  options.losos.common.hardening.malloc = {
    enable = lib.mkEnableOption ''
      GrapheneOS's hardened_malloc as the allocator of every dynamically
      linked process, preloaded through /etc/ld-nix.so.preload (the path
      nixpkgs' glibc reads, not /etc/ld.so.preload). Statically linked
      programs, Go's among them, keep their own allocator
    '';

    preloadFrom = lib.mkOption {
      type = lib.types.enum [
        "nixos"
        "package"
      ];
      default = "nixos";
      description = ''
        `nixos` preloads through `environment.memoryAllocator`, which copies
        the library into a store path of its own and gives AppArmor read
        rules for it. `package` preloads the package's own
        libhardened_malloc.so, for a system where a program also links that
        library: it has no DT_SONAME, so two files would be two allocators
        in one process.
      '';
    };

    deviceKernel = lib.mkOption {
      type = lib.types.bool;
      default = false;
      description = ''
        The device's own kernel boots, as on a Halium image, so the address
        space and page size are unknown at build time. The library is built
        for a 39-bit address space (512 MiB per size class, one arena), and
        the initrd tries it in a process of its own before the system
        preloads it from /run/losos/ld-nix.so.preload. Needs `preloadFrom`
        `package`.
      '';
    };
  };
}
