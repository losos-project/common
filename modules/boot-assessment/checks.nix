# Checks of boot assessment.
#
#   boot-assessment-programs  arming and the health gate on a sample
#                             grub.cfg and a real grubenv (programs-test.sh)
#   boot-assessment-eval      the wiring, evaluated, and GRUB's own syntax
#                             check of the counter
#
# The VM tests boot five times each, about ten minutes under TCG without
# KVM, and their disk image needs the kvm system feature, so they are not
# among the checks:
#   nix build .#checks.x86_64-linux.boot-assessment-eval.vm       (UEFI)
#   nix build .#checks.x86_64-linux.boot-assessment-eval.vmBios   (BIOS)
{
  pkgs,
  self,
  nixpkgs,
}:

let
  inherit (nixpkgs) lib;
  programs = import ./programs.nix { inherit pkgs; };

  system =
    settings:
    (lib.nixosSystem {
      modules = [
        self.nixosModules.boot-assessment
        {
          nixpkgs.hostPlatform = pkgs.stdenv.hostPlatform.system;
          boot.loader.grub = {
            efiSupport = true;
            device = "nodev";
          };
          fileSystems."/" = {
            device = "/dev/vda2";
            fsType = "ext4";
          };
          fileSystems."/boot" = {
            device = "/dev/vda1";
            fsType = "vfat";
          };
          system.stateVersion = "26.11";
        }
        settings
      ];
    }).config;

  on = {
    losos.common.bootAssessment = {
      enable = true;
      tries = 2;
      healthGate.units = [ "nginx.service" ];
    };
  };
  good = system on;
  systemdBoot = system {
    imports = [ on ];
    boot.loader.grub.enable = false;
    boot.loader.systemd-boot.enable = true;
  };
  btrfsBoot = system {
    imports = [ on ];
    fileSystems."/boot".fsType = lib.mkForce "btrfs";
  };

  must = cond: message: lib.assertMsg cond "boot-assessment: ${message}";
  failing = c: map (a: a.message) (lib.filter (a: !a.assertion) c.assertions);
  refuses = c: word: lib.any (lib.hasInfix word) (failing c);
  health = good.systemd.services.losos-boot-health;
  vm = efi: pkgs.testers.runNixOSTest (import ./vm-test.nix { inherit self efi; });
in
{
  boot-assessment-programs =
    pkgs.runCommand "boot-assessment-programs"
      {
        nativeBuildInputs = [
          programs.arm
          # Built for its shellcheck; the test runs its source.
          programs.health
          pkgs.grub2
        ];
        sources = ./.;
      }
      ''
        bash $sources/programs-test.sh $sources
        touch $out
      '';

  boot-assessment-eval =
    assert must (failing good == [ ]) "the GRUB system has failing assertions";
    assert must (refuses systemdBoot "boot.loader.grub.enable") "systemd-boot is not refused";
    assert must (refuses btrfsBoot "/boot") "a /boot GRUB cannot write is not refused";
    assert must (lib.hasInfix "save_env losos_tries" good.boot.loader.grub.extraConfig)
      "GRUB does not spend tries";
    assert must (lib.hasInfix "losos-boot-arm" good.boot.loader.grub.extraInstallCommands)
      "an install does not arm the counter";
    assert must (lib.hasInfix "BOOT_TRIES=2" good.boot.loader.grub.extraInstallCommands)
      "tries is not handed on";
    assert must (lib.elem "nginx.service" health.wants) "the gate does not pull in its units";
    assert must (lib.elem "multi-user.target" health.wantedBy) "the gate does not run";
    assert must (health.environment.BOOT_GRUBENV == "/boot/grub/grubenv") "the gate writes elsewhere";
    assert must (lib.elem "panic=10" good.boot.kernelParams) "a panic does not reboot";
    assert must (good.boot.initrd.systemd.services ? losos-boot-watchdog) "no initrd watchdog";
    pkgs.runCommand "boot-assessment-eval"
      {
        nativeBuildInputs = [ pkgs.grub2 ];
        counter = good.boot.loader.grub.extraConfig;
        passAsFile = [ "counter" ];
        passthru = {
          vm = vm true;
          vmBios = vm false;
        };
      }
      ''
        grub-script-check "$counterPath"
        echo "boot assessment is wired, and GRUB reads its counter" > $out
      '';
}
