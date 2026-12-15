# Kernel modules nothing needs that have a record of being the cheap half
# of an exploit chain, kept from loading by alias and by explicit modprobe.
{
  config,
  lib,
  pkgs,
  ...
}:

let
  cfg = config.losos.common.hardening;
  blocked = cfg.modules.blocked;
in
{
  options.losos.common.hardening.modules = {
    blocked = lib.mkOption {
      type = lib.types.listOf lib.types.str;
      default = [
        # Rare network protocols, most autoloaded by an unprivileged socket().
        "dccp"
        "sctp"
        "rds"
        "tipc"
        "n-hdlc"
        "ax25"
        "netrom"
        "x25"
        "rose"
        "decnet"
        "econet"
        "af_802154"
        "ipx"
        "appletalk"
        "psnap"
        "p8023"
        "p8022"
        "can"
        "atm"
        # Filesystems that parse untrusted on-disk structures in the kernel.
        "cramfs"
        "freevxfs"
        "jffs2"
        "hfs"
        "hfsplus"
        "udf"
        "ksmbd"
        "gfs2"
        # Hardware with direct memory access, or a bad track record.
        "firewire-core"
        "thunderbolt"
        "vivid"
      ];
      description = ''
        Modules the baseline keeps from loading. A system that needs one
        (SCTP, UDF media, a Thunderbolt dock, CAN) leaves it out; a system
        with a block list of its own sets this to `[ ]`. Never list what a
        container runtime needs: overlay, br_netfilter, bridge, veth, vxlan,
        nf_conntrack, iscsi_tcp, dm_crypt.
      '';
    };

    blockExplicitLoad = lib.mkOption {
      type = lib.types.bool;
      default = true;
      description = ''
        Also refuse `modprobe <module>` for each blocked module, with an
        `install <module> false` line. `boot.blacklistedKernelModules` alone
        stops only loading by alias.
      '';
    };
  };

  config = lib.mkIf (cfg.enable && blocked != [ ]) {
    boot.blacklistedKernelModules = blocked;
    # A store path, since /bin/false does not exist on NixOS.
    boot.extraModprobeConfig = lib.mkIf cfg.modules.blockExplicitLoad (
      lib.concatMapStringsSep "\n" (m: "install ${m} ${pkgs.coreutils}/bin/false") blocked
    );
  };
}
