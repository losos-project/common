# Kernel hardening and hardened_malloc, under losos.common.hardening.
#
# The baseline (`enable`) is built from KSPP primitives: the kernel command
# line, sysctls, a module block list that also refuses an explicit modprobe,
# lockdown, the IOMMU and BPF JIT hardening. hardened_malloc and the
# opt-ins (AppArmor, no SMT, USBGuard, module certificates in the kernel
# image) have switches of their own and apply whether or not the baseline is
# on.
#
# Each setting the two systems disagree on is an option, documented with
# what it costs; nothing here looks at the host to decide.
{
  key = "losos-common-hardening";
  _file = ./default.nix;
  imports = [
    ./options.nix
    ./options-malloc.nix
    ./command-line.nix
    ./sysctls.nix
    ./kernel-modules.nix
    ./malloc.nix
    ./opt-ins.nix
    ./module-signatures.nix
  ];
}
