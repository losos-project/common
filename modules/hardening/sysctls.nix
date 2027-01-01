# Sysctls: BPF, the KSPP set and the network stack (options.nix). They
# apply on any kernel the system runs, a vendor kernel included.
{
  config,
  lib,
  pkgs,
  ...
}:

let
  cfg = config.losos.common.hardening;
  rp = cfg.network.reversePathFilter;
in
{
  config = lib.mkIf cfg.enable {
    boot.kernel.sysctl = lib.mkMerge [
      (lib.mkIf cfg.bpf {
        # 1 cannot be undone until the next boot; nixpkgs' kernel starts at
        # 2, which root may turn back off.
        "kernel.unprivileged_bpf_disabled" = 1;
        # Blind the constants in every JIT-compiled program, root's too,
        # against JIT spraying.
        "net.core.bpf_jit_harden" = 2;
      })

      (lib.mkIf cfg.sysctls {
        # Kernel addresses and logs, hidden from root as well.
        "kernel.kptr_restrict" = 2;
        "kernel.dmesg_restrict" = 1;
        "kernel.printk" = "3 3 3 3";
        "kernel.perf_event_paranoid" = 3;
        # 2, admin only, rather than 3, nobody: 3 cannot be undone without a
        # reboot and leaves no way to attach a debugger.
        "kernel.yama.ptrace_scope" = 2;
        # SysRq is a physical-console escalation.
        "kernel.sysrq" = 0;

        # Recurring local privilege escalation primitives.
        "vm.unprivileged_userfaultfd" = 0;
        "dev.tty.ldisc_autoload" = 0;

        # Link, FIFO and file confusion in world-writable directories.
        "fs.protected_symlinks" = 1;
        "fs.protected_hardlinks" = 1;
        "fs.protected_fifos" = 2;
        "fs.protected_regular" = 2;
        "fs.suid_dumpable" = 0;

        # Full ASLR, and core dumps that go nowhere: a dump of a daemon holds
        # its secrets.
        "kernel.randomize_va_space" = 2;
        "kernel.core_pattern" = "|${pkgs.coreutils}/bin/false";
      })

      # The most address randomisation x86-64 has for mmap; the default is
      # 28. Other architectures have other limits and refuse this value.
      (lib.mkIf (cfg.sysctls && pkgs.stdenv.hostPlatform.isx86_64) {
        "vm.mmap_rnd_bits" = 32;
      })

      (lib.mkIf cfg.network.enable {
        "net.ipv4.tcp_syncookies" = 1;
        # Ignore a stray RST for a connection that is closing (RFC 1337).
        "net.ipv4.tcp_rfc1337" = 1;
        "net.ipv4.conf.all.accept_source_route" = 0;
        "net.ipv4.conf.default.accept_source_route" = 0;
        "net.ipv6.conf.all.accept_source_route" = 0;
        "net.ipv6.conf.default.accept_source_route" = 0;
        "net.ipv4.conf.all.accept_redirects" = 0;
        "net.ipv4.conf.default.accept_redirects" = 0;
        "net.ipv4.conf.all.secure_redirects" = 0;
        "net.ipv4.conf.default.secure_redirects" = 0;
        "net.ipv6.conf.all.accept_redirects" = 0;
        "net.ipv6.conf.default.accept_redirects" = 0;
        "net.ipv4.icmp_echo_ignore_broadcasts" = 1;
        "net.ipv4.icmp_ignore_bogus_error_responses" = 1;
      })

      (lib.mkIf (cfg.network.enable && rp != null) {
        "net.ipv4.conf.all.rp_filter" = rp;
        "net.ipv4.conf.default.rp_filter" = rp;
      })
    ];

    # Only the closing direction is ever set; leaving them available is
    # leaving NixOS's default alone.
    security.allowUserNamespaces = lib.mkIf (!cfg.userNamespaces) false;
  };
}
