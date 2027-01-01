# The baseline's options and the opt-ins. hardened_malloc's are in
# options-malloc.nix.
{ lib, ... }:

let
  inherit (lib) mkOption mkEnableOption types;

  # A switch that is on by default.
  on =
    description:
    mkOption {
      type = types.bool;
      default = true;
      inherit description;
    };

  # A switch that is off by default.
  off =
    description:
    mkOption {
      type = types.bool;
      default = false;
      inherit description;
    };
in
{
  options.losos.common.hardening = {
    enable = mkEnableOption "the kernel hardening baseline: command line, sysctls, the module block list, the IOMMU and BPF";

    commandLine = {
      enable = on ''
        Put the hardening parameters on the kernel's command line. Turn it
        off for a system that does not set its kernel's command line, such
        as a container; the sysctls still apply there.
      '';
      memory = on ''
        KSPP allocator and stack parameters: `slab_nomerge`,
        `init_on_alloc=1`, `init_on_free=1`, `page_alloc.shuffle=1`,
        `randomize_kstack_offset=on`, and on x86_64 `vsyscall=none`.
        `init_on_free` costs measurable throughput.
      '';
      disableDebugfs = on ''
        `debugfs=off`. Takes away tracing and profiling tools that read
        debugfs.
      '';
      cpuMitigations = on ''
        On x86, force the CPU side-channel mitigations the kernel applies by
        default on affected hardware (`spectre_v2=on`, `mds=full`,
        `tsx=off` and the rest), so a later default cannot drop them. SMT
        stays on; see `nosmt`.
      '';
      protectProcessMemory = off ''
        `proc_mem.force_override=never`: a write through /proc/PID/mem keeps
        to the page protections, so a process cannot patch read-only code.
        Takes that way from debuggers too.
      '';
      disable32Bit = off ''
        `ia32_emulation=0` on x86_64: no 32-bit system calls. 32-bit
        programs stop running, in containers too and most of Steam's games
        among them; virtual machines are not affected.
      '';
    };

    lockdown = mkOption {
      type = types.enum [
        "none"
        "integrity"
        "confidentiality"
      ];
      default = "none";
      description = ''
        The kernel's lockdown mode on the command line. `integrity` refuses
        /dev/mem, unsigned kexec, raw MSR and PCI writes and unsigned
        modules, and stops hibernation. `confidentiality` also stops root
        reading kernel memory, which takes perf, kprobes and tracing away.
        `none` leaves MSR writes to root, which CPU undervolting needs.
      '';
    };

    moduleSignatures = {
      enforce = off ''
        `module.sig_enforce=1`: the kernel loads only signed modules. Turn it
        on only where the booted kernel image carries the certificates of
        every module the system installs; nixpkgs' kernel image carries none,
        and with it the kernel would load no module at all.
        `embedCertificates` builds such an image and turns this on.
      '';
      embedCertificates = off ''
        Enforce module signatures the way LosOS Desktop does. Off by
        default; needs a kernel that supports module signing
        (`CONFIG_MODULE_SIG`, nixpkgs' kernels do) and one built by
        nixpkgs' `rebuildImage`; adds a second link of the kernel image to
        every rebuild, with the certificate of every module in
        `system.modulesTree` inserted; and has not been tested on the
        LosOS box's on-device rebuild. It sets `enforce`, links the image
        as `$toplevel/kernel` and in `system.build.kernelImage`, and points
        the bootspec at it, which systemd-boot reads and GRUB does not. A
        boot path that takes another kernel, such as a UKI, uses
        `system.build.kernelImage` itself; if the plain kernel boots with
        `enforce` on, no module loads.
      '';
    };

    iommu = {
      enable = on ''
        Translate every device's DMA through the IOMMU (`iommu.passthrough=0`),
        invalidate its cache at unmap time (`iommu.strict=1`), and on x86 turn
        Intel's IOMMU on (`intel_iommu=on`), which nixpkgs leaves off.
      '';
      disableEarlyPciDma = off ''
        `efi=disable_early_pci_dma`: clear bus mastering on PCI bridges before
        the IOMMU is set up, closing the DMA window at boot. The kernel's own
        help warns that it breaks some machines.
      '';
      amdForceIsolation = off ''
        `amd_iommu=force_isolation`: a separate IOMMU domain for every device
        on AMD. Some devices that share DMA aliases fail under it.
      '';
    };

    kernelImage = {
      protect = on ''
        `security.protectKernelImage`, with the command line: no kexec and no hibernation, so the
        running kernel cannot be replaced past the boot chain and RAM with
        disk keys in it is never written to disk.
      '';
      pageTableIsolation = on ''
        `security.forcePageTableIsolation`, with the command line: page table isolation even where
        the CPU does not need it for Meltdown.
      '';
    };

    bpf = on ''
      `kernel.unprivileged_bpf_disabled = 1` (cannot be undone until the next
      boot) and `net.core.bpf_jit_harden = 2` (constant blinding for every
      JIT-compiled program, root's included). Root's BPF users keep working.
    '';

    sysctls = on ''
      KSPP sysctls: kernel pointers and logs hidden even from root, perf and
      ptrace restricted, SysRq off, userfaultfd and line discipline
      autoloading closed, protected links, FIFOs and files, full ASLR with
      the most mmap bits x86-64 has, and core dumps that go nowhere.
    '';

    network = {
      enable = on ''
        No source routing, no ICMP redirects, SYN cookies, stray resets of
        closing connections (RFC 1337), broadcast and bogus ICMP ignored. `send_redirects` and `ip_forward` are left alone,
        so a machine running a container network can still forward.
      '';
      reversePathFilter = mkOption {
        type = types.nullOr (
          types.enum [
            0
            1
            2
          ]
        );
        default = 2;
        description = ''
          `net.ipv4.conf.{all,default}.rp_filter`, or null to leave it to the
          system. 2 is loose. 1 (strict) is on most checklists, but it drops
          multicast replies on a multi-homed machine, mDNS among them, and
          Calico does not work under it.
        '';
      };
    };

    userNamespaces = on ''
      Keep user namespaces available. Off sets `user.max_user_namespaces` to
      0, which stops kubelets, containerd, rootless Podman and browser
      sandboxes.
    '';

    apparmor.enable = mkEnableOption "AppArmor with nixpkgs' profile collection; unconfined processes are not killed";
    nosmt.enable = mkEnableOption "turning simultaneous multithreading off, which halves the logical cores";
    usbguard.enable = mkEnableOption "USBGuard: devices present at boot keep working, new ones are blocked";
  };
}
