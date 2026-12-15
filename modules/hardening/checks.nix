# Eval-only checks: a minimal NixOS system per profile, and assertions on
# the kernel command line, sysctls, block list and preload it ends up with.
# Nothing boots; each check is a derivation that exists only if its
# assertions held.
{
  pkgs,
  self,
  nixpkgs,
}:

let
  inherit (nixpkgs) lib;
  inherit (lib)
    assertMsg
    elem
    all
    any
    ;

  evaluate =
    profile:
    (lib.nixosSystem {
      modules = [
        self.nixosModules.hardening
        {
          nixpkgs.hostPlatform = pkgs.stdenv.hostPlatform.system;
          boot.loader.grub.enable = false;
          fileSystems."/" = {
            device = "none";
            fsType = "tmpfs";
          };
          system.stateVersion = "26.11";
        }
        profile
      ];
    }).config;

  # Comparing strings with store paths in them needs the paths as text.
  plain = builtins.unsafeDiscardStringContext;
  failing = c: map (a: a.message) (lib.filter (a: !a.assertion) c.assertions);
  params = c: c.boot.kernelParams;
  sysctl = c: name: c.boot.kernel.sysctl.${name} or null;
  has = c: p: elem p (params c);
  hasAll = c: all (has c);
  lacksAll = c: ps: !(any (has c) ps);

  # A derivation whose name is the check's, built only if every assertion holds.
  check =
    name: assertions:
    assert all lib.id assertions;
    pkgs.runCommand "hardening-${name}" { } "touch $out";

  isx86 = pkgs.stdenv.hostPlatform.isx86;

  profiles = lib.mapAttrs (_: evaluate) (import ./profiles.nix);
  inherit (profiles)
    defaults
    off
    appliance
    desktop
    halium
    optIns
    closed
    ;
in
{
  hardening-defaults = check "defaults" [
    (assertMsg (hasAll defaults [
      "slab_nomerge"
      "init_on_free=1"
      "debugfs=off"
      "iommu.passthrough=0"
      "iommu.strict=1"
    ]) "the default baseline lacks a KSPP or IOMMU parameter")
    (assertMsg (has defaults "intel_iommu=on" == isx86) "intel_iommu=on belongs on x86 only")
    (assertMsg (lacksAll defaults [
      "module.sig_enforce=1"
      "efi=disable_early_pci_dma"
      "amd_iommu=force_isolation"
      "nosmt"
    ]) "a default turned on a parameter that can stop a machine booting")
    (assertMsg (!(lib.any (lib.hasPrefix "lockdown=") (params defaults))) "lockdown is on by default")
    (assertMsg (sysctl defaults "net.ipv4.conf.all.rp_filter" == 2) "rp_filter is not loose (2)")
    (assertMsg (sysctl defaults "kernel.unprivileged_bpf_disabled" == 1) "unprivileged BPF is not off")
    (assertMsg (sysctl defaults "net.core.bpf_jit_harden" == 2) "the BPF JIT is not hardened")
    (assertMsg (
      sysctl defaults "net.ipv4.ip_forward" == null
    ) "ip_forward is set; container runtimes own it")
    (assertMsg defaults.security.allowUserNamespaces "user namespaces are closed by default")
    (assertMsg (elem "sctp" defaults.boot.blacklistedKernelModules) "sctp is not blocked")
    (assertMsg (lib.hasInfix "install sctp ${plain "${pkgs.coreutils}"}/bin/false" (plain defaults.boot.extraModprobeConfig)) "modprobe sctp is not refused")
    (assertMsg (!(elem "overlay" defaults.boot.blacklistedKernelModules)) "overlay is blocked")
    (assertMsg (!(defaults.environment.etc ? "ld-nix.so.preload")) "hardened_malloc is on by default")
    (assertMsg (failing defaults == [ ]) "assertions fail: ${toString (failing defaults)}")
  ];

  hardening-off = check "off" [
    (assertMsg (
      params off == [ ]
      || lacksAll off [
        "slab_nomerge"
        "iommu.strict=1"
      ]
    ) "the baseline applies while off")
    (assertMsg (sysctl off "kernel.kptr_restrict" != 2) "sysctls apply while off")
    (assertMsg (off.boot.blacklistedKernelModules == [ ]) "the block list applies while off")
  ];

  hardening-appliance = check "appliance" [
    (assertMsg (hasAll appliance [
      "efi=disable_early_pci_dma"
      "amd_iommu=force_isolation"
    ]) "the IOMMU opt-ins are missing")
    (assertMsg appliance.security.protectKernelImage "the kernel image is not protected")
  ];

  hardening-desktop = check "desktop" [
    (assertMsg (has desktop "module.sig_enforce=1") "module signatures are not enforced")
    (assertMsg (has desktop "lockdown=integrity") "lockdown=integrity is missing")
    (assertMsg (lacksAll desktop [
      "slab_nomerge"
      "debugfs=off"
      "spectre_v2=on"
    ]) "a switched-off group still applies")
    (assertMsg (sysctl desktop "kernel.kptr_restrict" != 2) "KSPP sysctls apply with sysctls off")
    (assertMsg (sysctl desktop "net.core.bpf_jit_harden" == 2) "BPF hardening is missing")
    (assertMsg (
      desktop.boot.extraModprobeConfig == off.boot.extraModprobeConfig
    ) "an empty block list wrote modprobe lines")
    (assertMsg (lib.hasSuffix "/lib/libhardened_malloc.so\n"
      desktop.environment.etc."ld-nix.so.preload".text
    ) "the package's library is not preloaded")
    (assertMsg (
      desktop.environment.memoryAllocator.provider == "libc"
    ) "the NixOS provider is set alongside the package preload")
    (assertMsg (failing desktop == [ ]) "assertions fail: ${toString (failing desktop)}")
  ];

  hardening-halium = check "halium" [
    (assertMsg (params halium == params off) "a build without its own kernel got kernel parameters")
    (assertMsg (
      sysctl halium "kernel.unprivileged_bpf_disabled" == 1
    ) "the sysctls must apply on a vendor kernel")
    (assertMsg (
      halium.environment.etc."ld-nix.so.preload".source == "/run/losos/ld-nix.so.preload"
    ) "the preload does not follow the initrd's trial")
    (assertMsg (
      halium.boot.initrd.systemd.services ? losos-allocator-trial
    ) "the initrd does not try hardened_malloc")
  ];

  hardening-opt-ins = check "opt-ins" [
    (assertMsg (
      optIns.environment.memoryAllocator.provider == "graphene-hardened"
    ) "malloc is not preloaded through NixOS")
    (assertMsg optIns.security.apparmor.enable "AppArmor is off")
    (assertMsg (!optIns.security.allowSimultaneousMultithreading) "SMT is on")
    (assertMsg optIns.services.usbguard.enable "USBGuard is off")
    # The opt-ins do not need the baseline.
    (assertMsg (
      sysctl optIns "net.ipv4.conf.all.rp_filter" == null
    ) "the baseline applied without enable")
  ];

  hardening-closed = check "closed" [
    (assertMsg (!closed.security.allowUserNamespaces) "user namespaces stay open")
    (assertMsg (sysctl closed "net.ipv4.conf.all.rp_filter" == 1) "rp_filter is not strict")
  ];
}
