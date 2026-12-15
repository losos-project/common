# systemd-boot with boot assessment, under UEFI. A good first entry is
# blessed; an entry whose health gate fails is started for each of its two
# tries, never blessed, and then the older entry starts again.
{ self }:

let
  base =
    { pkgs, ... }:
    {
      imports = [ self.nixosModules.boot-assessment ];
      virtualisation.useBootLoader = true;
      virtualisation.useEFIBoot = true;
      boot.loader.systemd-boot.enable = true;
      boot.loader.efi.canTouchEfiVariables = true;
      system.switch.enable = true;
      nix.enable = true;
      environment.etc."machine-id".text = "1234567890abcdef1234567890abcdef\n";
      systemd.services.healthy = {
        wantedBy = [ "multi-user.target" ];
        serviceConfig.ExecStart = "${pkgs.coreutils}/bin/sleep infinity";
      };
      losos.common.bootAssessment = {
        enable = true;
        loader = "systemd-boot";
        tries = 2;
        healthGate = {
          units = [ "healthy.service" ];
          timeout = 60;
        };
      };
    };
in
{
  name = "boot-assessment-systemd-boot";

  nodes = {
    machine =
      { nodes, ... }:
      {
        imports = [ base ];
        system.extraDependencies = [ nodes.broken.system.build.toplevel ];
      };

    broken =
      { pkgs, ... }:
      {
        imports = [ base ];
        systemd.services.unhealthy = {
          serviceConfig = {
            Type = "oneshot";
            ExecStart = "${pkgs.coreutils}/bin/false";
          };
        };
        losos.common.bootAssessment.healthGate.units = [ "unhealthy.service" ];
      };
  };

  testScript =
    { nodes, ... }:
    let
      good = nodes.machine.system.build.toplevel;
      bad = nodes.broken.system.build.toplevel;
    in
    ''
      def current(path):
          machine.succeed(f'test "$(readlink -f /run/current-system)" = "{path}"')

      def entry(generation, suffix):
          names = machine.succeed(
              f"grep -l 'version Generation {generation} ' /boot/loader/entries/nixos-*.conf"
          ).split()
          assert len(names) == 1 and names[0].endswith(f"{suffix}.conf"), names

      machine.start(allow_reboot=True)

      with subtest("the first entry is counted, passes the gate and is blessed"):
          machine.succeed("test -e /sys/firmware/efi/efivars/LoaderBootCountPath-4a67b082-0a4c-41cf-b6c7-440b29bb8c4f")
          machine.wait_for_unit("losos-boot-health.service")
          machine.wait_for_unit("systemd-bless-boot.service")
          entry(1, "")
          current("${good}")
          machine.succeed("grep -qw 'panic=10' /proc/cmdline")

      with subtest("an entry that fails the gate spends its tries"):
          machine.succeed("nix-env -p /nix/var/nix/profiles/system --set ${bad}")
          machine.succeed("${bad}/bin/switch-to-configuration boot")
          entry(2, "+2")
          for left, done in [(1, 1), (0, 2)]:
              machine.reboot()
              machine.wait_for_unit("multi-user.target")
              current("${bad}")
              machine.wait_until_succeeds("systemctl is-failed losos-boot-health.service")
              machine.fail("systemctl is-active systemd-bless-boot.service")
              entry(2, f"+{left}-{done}")

      with subtest("then the older entry starts again"):
          machine.reboot()
          machine.wait_for_unit("multi-user.target")
          current("${good}")
          entry(2, "+0-2")
    '';
}
