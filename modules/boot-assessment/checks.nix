# Checks of boot assessment.
#
#   boot-assessment-programs  the counter and the bless on a directory tree
#   boot-assessment-eval      both loaders' wiring, evaluated
#
# The VM test (vm-test.nix: systemd-boot falls back from an entry that fails
# the health gate) boots three times, which takes minutes with KVM and far
# longer without, so it is not among the checks:
#   nix build .#checks.x86_64-linux.boot-assessment-eval.vm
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
    (nixpkgs.lib.nixosSystem {
      modules = [
        self.nixosModules.boot-assessment
        {
          nixpkgs.hostPlatform = pkgs.stdenv.hostPlatform.system;
          fileSystems."/" = {
            device = "/dev/vda";
            fsType = "ext4";
          };
          system.stateVersion = "26.11";
        }
        settings
      ];
    }).config;

  sdBoot = system {
    boot.loader.systemd-boot.enable = true;
    losos.common.bootAssessment = {
      enable = true;
      loader = "systemd-boot";
      tries = 2;
      healthGate.units = [ "nginx.service" ];
    };
  };

  limine = system {
    boot.loader.grub.enable = false;
    losos.common.bootAssessment = {
      enable = true;
      loader = "limine";
      initrdTimeout = 300;
      limine = {
        entryName = "os_1";
        partitionParameter = "losos.esp";
      };
    };
  };

  must = cond: message: lib.assertMsg cond "boot-assessment: ${message}";
  initrdUnits = config: config.boot.initrd.systemd.services;
  failed = config: lib.filter (a: !a.assertion) config.assertions;
in
{
  boot-assessment-programs =
    pkgs.runCommand "boot-assessment-programs"
      {
        nativeBuildInputs = [
          programs.count
          programs.bless
          # Built for their shellcheck; the VM test runs them.
          programs.health
          programs.watchdog
        ];
      }
      ''
        export BOOT_ENTRY_NAME=os_2 BOOT_MENU_COMMAND="echo menu" HOME=$PWD
        mkdir -p esp/EFI/Linux esp/EFI/BOOT
        touch esp/EFI/Linux/os_1.efi esp/EFI/Linux/os_2+3-0.efi
        menu() {
          printf 'timeout: 3\n\n'
          printf '/OS 2\n    path: boot():/EFI/Linux/os_2%s.efi\n\n' "$1"
          printf '/OS 1\n    path: boot():/EFI/Linux/os_1.efi\n\n'
        }
        menu +3-0 > esp/limine.conf
        menu +3-0 > esp/EFI/BOOT/limine.conf

        check() { [ "$(cd esp/EFI/Linux && ls | tr '\n' ' ')" = "$1" ] || { ls esp/EFI/Linux; exit 1; }; }
        # The programs keep their record in /run, which the sandbox lacks.
        sed 's|^state=.*|state=$PWD/state|' ${lib.getExe programs.count} > count
        sed 's|^state=.*|state=$PWD/state|' ${lib.getExe programs.bless} > bless
        chmod +x count bless

        ./count --dir esp | grep -qx 'Spent one try of os_2; 2 left.'
        check "os_1.efi os_2+2-1.efi "
        [ "$(cat state/left)" = 2 ]
        # Both menus follow the name, in the same order.
        menu +2-1 | cmp - esp/limine.conf
        menu +2-1 | cmp - esp/EFI/BOOT/limine.conf
        ./count --dir esp > /dev/null
        menu +1-2 | cmp - esp/limine.conf
        # The last try: the entry goes behind the older one.
        ./count --dir esp > /dev/null
        check "os_1.efi os_2+0-3.efi "
        printf 'timeout: 3\n\n/OS 1\n    path: boot():/EFI/Linux/os_1.efi\n\n/OS 2\n    path: boot():/EFI/Linux/os_2+0-3.efi\n\n' \
          | cmp - esp/limine.conf
        # No try left: nothing renamed, the menu untouched.
        [ -z "$(./count --dir esp)" ]
        check "os_1.efi os_2+0-3.efi "

        ./bless --dir esp | grep -qx 'menu --esp esp'
        check "os_1.efi os_2.efi "
        # An uncounted entry is left alone.
        [ -z "$(./bless --dir esp)" ] && [ -z "$(./count --dir esp)" ]
        check "os_1.efi os_2.efi "
        # A count without the done half, as an older sysupdate wrote it.
        mv esp/EFI/Linux/os_2.efi esp/EFI/Linux/os_2+1.efi
        ./count --dir esp > /dev/null
        check "os_1.efi os_2+0-1.efi "
        touch $out
      '';

  boot-assessment-eval =
    assert must (failed sdBoot == [ ]) "the systemd-boot system has failing assertions";
    assert must (failed limine == [ ])
      "the Limine system has failing assertions: ${toString (map (a: a.message) (failed limine))}";
    assert must sdBoot.boot.loader.systemd-boot.bootCounting.enable "systemd-boot does not count";
    assert must (sdBoot.boot.loader.systemd-boot.bootCounting.tries == 2) "tries is not handed on";
    assert must (lib.elem "boot-complete.target" sdBoot.systemd.services.losos-boot-health.requiredBy)
      "the health gate is not in front of boot-complete.target";
    assert must (lib.elem "nginx.service" sdBoot.systemd.services.losos-boot-health.wants)
      "the health gate does not pull in its units";
    assert must (lib.elem "panic=10" sdBoot.boot.kernelParams) "a panic does not reboot";
    assert must (initrdUnits sdBoot ? losos-boot-watchdog) "no initrd watchdog";
    assert must (!(initrdUnits sdBoot ? losos-boot-count)) "systemd-boot counts twice";
    assert must (!(sdBoot.systemd.services ? losos-boot-bless)) "systemd-boot is blessed twice";
    assert must (
      (initrdUnits limine).losos-boot-count.environment.BOOT_PARTITION_PARAMETER == "losos.esp"
    ) "the Limine counter does not read the partition parameter";
    assert must (lib.elem "initrd.target" (initrdUnits limine)
    .losos-boot-count.wantedBy) "the Limine counter is not in the initrd";
    assert must (
      (initrdUnits limine).losos-boot-watchdog.environment.BOOT_INITRD_TIMEOUT == "300"
    ) "the watchdog does not take its timeout";
    assert must (lib.elem "vfat" limine.boot.initrd.availableKernelModules)
      "the initrd cannot mount the ESP";
    assert must (lib.elem "boot-complete.target" limine.systemd.services.losos-boot-bless.requires)
      "the bless does not wait for boot-complete.target";
    assert must (!limine.boot.loader.systemd-boot.bootCounting.enable) "Limine turned on systemd-boot";
    pkgs.runCommand "boot-assessment-eval"
      {
        passthru.vm = pkgs.testers.runNixOSTest (import ./vm-test.nix { inherit self; });
      }
      ''
        echo "boot assessment is wired for both loaders" > $out
      '';
}
