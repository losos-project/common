# The kernel command line: allocator, side channels, the IOMMU, module
# signatures and lockdown (options.nix).
{
  config,
  lib,
  pkgs,
  ...
}:

let
  cfg = config.losos.common.hardening;
  cmd = cfg.commandLine;
  inherit (pkgs.stdenv.hostPlatform) isx86 isx86_64;
  inherit (lib) optional optionals;

  memory = [
    # Same-size slab caches stay apart, and pages are zeroed when handed
    # out and when freed, so freed memory never carries secrets onward.
    "slab_nomerge"
    "init_on_alloc=1"
    "init_on_free=1"
    "page_alloc.shuffle=1"
    "randomize_kstack_offset=on"
  ]
  # The legacy vsyscall page is a fixed-address executable mapping, a
  # permanent source of ROP gadgets.
  ++ optional isx86_64 "vsyscall=none";

  # Each forces a mitigation the kernel already applies on affected
  # hardware, so that a changed default cannot drop it; on unaffected CPUs
  # they do nothing.
  cpuMitigations = [
    "spectre_v2=on"
    "spec_store_bypass_disable=on"
    "l1tf=flush"
    "mds=full"
    "tsx=off"
    "tsx_async_abort=full"
    "kvm.nx_huge_pages=force"
  ];

  params =
    optional cfg.moduleSignatures.enforce "module.sig_enforce=1"
    ++ optionals cmd.memory memory
    ++ optional cmd.disableDebugfs "debugfs=off"
    ++ optional cmd.protectProcessMemory "proc_mem.force_override=never"
    ++ optional (cmd.disable32Bit && isx86_64) "ia32_emulation=0"
    ++ optionals (cmd.cpuMitigations && isx86) cpuMitigations
    ++ optional cfg.iommu.disableEarlyPciDma "efi=disable_early_pci_dma"
    # AMD's IOMMU is on whenever the firmware describes one; Intel's is off
    # unless asked for, since nixpkgs leaves INTEL_IOMMU_DEFAULT_ON unset.
    ++ optional (cfg.iommu.enable && isx86) "intel_iommu=on"
    ++ optional cfg.iommu.amdForceIsolation "amd_iommu=force_isolation"
    ++ optionals cfg.iommu.enable [
      # No identity mapping on a driver's request.
      "iommu.passthrough=0"
      # In lazy mode a device can reach a buffer for a while after the
      # kernel freed and reused it.
      "iommu.strict=1"
    ]
    # An early parameter: the kernel locks down before anything runs, and
    # nothing can lower the mode afterwards.
    ++ optional (cfg.lockdown != "none") "lockdown=${cfg.lockdown}";
in
{
  config = lib.mkIf cfg.enable {
    boot.kernelParams = lib.mkIf cmd.enable params;

    # Both put parameters on the command line, so they follow it: the first
    # adds `nohibernate` and kernel.kexec_load_disabled, the second `pti=on`.
    security.protectKernelImage = lib.mkIf (cmd.enable && cfg.kernelImage.protect) true;
    security.forcePageTableIsolation = lib.mkIf (cmd.enable && cfg.kernelImage.pageTableIsolation) true;
  };
}
