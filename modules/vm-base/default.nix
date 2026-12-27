# Lean self-hosted NixOS virtual machine guest base built from
# losos-project/common and its pinned nixpkgs, with no external distribution
# base. Guests grow their root partition on first boot, accept NoCloud
# cloud-init seeds (CIDATA), shut down cleanly on ACPI poweroff, and carry
# Nix pinned to the flake's nixpkgs plus nix-ld for dynamic binaries.
{
  config,
  lib,
  pkgs,
  ...
}:

let
  cfg = config.losos.common.vmBase;
  basePackages = with pkgs; [
    nix
    bashInteractive
    coreutils
    gnugrep
    gnused
    gawk
    findutils
    which
    gnutar
    gzip
    xz
    zstd
    git
    curl
    openssh
    cacert
    jq
    gh
    python3
    util-linux
    e2fsprogs
    iproute2
    procps
  ];
  gitConfig = ''
    [safe]
        directory = *
    [init]
        defaultBranch = main
    [advice]
        detachedHead = false
  '';
in
{
  imports = [ ./options.nix ];

  config = lib.mkIf cfg.enable {
    system.stateVersion = lib.mkDefault cfg.stateVersion;

    networking = {
      hostName = lib.mkDefault cfg.hostName;
      useDHCP = lib.mkDefault true;
      firewall.enable = lib.mkDefault cfg.firewall;
    };

    boot = {
      growPartition = true;
      kernelParams = [ "console=ttyS0,115200n8" ];
      initrd.availableKernelModules = [
        "virtio_pci"
        "virtio_blk"
        "virtio_net"
        "virtio_scsi"
        "virtio_rng"
        "ext4"
        "squashfs"
        "vfat"
        "iso9660"
      ];
      tmp.useTmpfs = lib.mkDefault false;
      loader = {
        timeout = lib.mkDefault 1;
        grub = lib.mkIf (!cfg.efi) {
          enable = true;
          device = lib.mkDefault "/dev/vda";
          forceInstall = lib.mkDefault true;
        };
        systemd-boot.enable = lib.mkIf cfg.efi (lib.mkDefault true);
        efi.canTouchEfiVariables = lib.mkIf cfg.efi (lib.mkDefault false);
      };
    };

    fileSystems = {
      "/" = lib.mkDefault {
        device = "/dev/disk/by-label/nixos";
        fsType = "ext4";
        autoResize = true;
      };
      "/boot" = lib.mkIf cfg.efi (
        lib.mkDefault {
          device = "/dev/disk/by-label/ESP";
          fsType = "vfat";
        }
      );
    };

    users.mutableUsers = lib.mkDefault true;

    services = {
      cloud-init = {
        enable = true;
        network.enable = false;
        settings.datasource_list = [ "NoCloud" ];
      };
      logind.settings.Login.HandlePowerKey = lib.mkDefault "poweroff";
      journald.settings.Journal = {
        SystemMaxUse = lib.mkDefault "100M";
        MaxRetentionSec = lib.mkDefault "7day";
      };
    };

    programs.nix-ld = {
      enable = true;
      libraries = with pkgs; [
        stdenv.cc.cc.lib
        glibc
        zlib
        openssl
        curl
      ];
    };

    system.activationScripts.binbash.text = ''
      ln -sfn ${pkgs.bashInteractive}/bin/bash /bin/bash
    '';

    nix = {
      channel.enable = lib.mkDefault false;
      settings = {
        experimental-features = [
          "nix-command"
          "flakes"
        ];
        accept-flake-config = true;
        fallback = true;
        warn-dirty = false;
      };
      registry.nixpkgs = lib.mkIf cfg.nixRegistry {
        to = {
          type = "path";
          path = "${pkgs.path}";
        };
      };
    };

    environment = {
      systemPackages = basePackages ++ cfg.extraPackages;
      etc."losos-vm-base".text = "losos-project/common\n";
      etc."gitconfig".text = gitConfig;
    };
  };
}
