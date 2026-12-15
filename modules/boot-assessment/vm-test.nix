# GRUB with boot assessment, under UEFI (efi = true) or a legacy BIOS. A
# good first generation is blessed. A second one whose health gate fails
# is started for each of its two tries, reboots itself after each, and
# then GRUB starts the first one again, by itself.
{ self, efi }:

let
  base =
    { pkgs, ... }:
    {
      imports = [ self.nixosModules.boot-assessment ];
      virtualisation = {
        useBootLoader = true;
        useEFIBoot = efi;
        useBIOSBoot = !efi;
      };
      boot.loader.grub = {
        enable = true;
        efiSupport = efi;
        # On the serial console, so the test can see each start.
        extraConfig = "serial; terminal_output serial";
      };
      boot.loader.efi.canTouchEfiVariables = efi;
      boot.loader.timeout = 1;
      system.switch.enable = true;
      systemd.services.healthy = {
        wantedBy = [ "multi-user.target" ];
        serviceConfig.ExecStart = "${pkgs.coreutils}/bin/sleep infinity";
      };
      losos.common.bootAssessment = {
        enable = true;
        tries = 2;
        healthGate = {
          units = [ "healthy.service" ];
          # Generous: a boot under TCG is slow.
          timeout = 1800;
        };
      };
    };
in
{
  name = "boot-assessment-grub-${if efi then "uefi" else "bios"}";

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
        systemd.services.unhealthy.serviceConfig = {
          Type = "oneshot";
          ExecStart = "${pkgs.coreutils}/bin/false";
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
      from datetime import timedelta

      def env(name):
          return machine.succeed(
              f"grub-editenv /boot/grub/grubenv list | sed -n 's/^{name}=//p'"
          ).strip()

      def drain_shell():
          # Starts the test does not connect to leave their shell's
          # greeting in the socket; drop it so the next connect waits
          # for the start that is running now.
          shell = machine.shell
          assert shell is not None
          shell.setblocking(False)
          try:
              while shell.recv(4096):
                  pass
          except BlockingIOError:
              pass
          shell.setblocking(True)

      machine.start(allow_reboot=True)

      with subtest("the first generation passes the gate and is known good"):
          machine.wait_until_succeeds(
              "grub-editenv /boot/grub/grubenv list | grep -qx 'losos_good=${baseNameOf good}'",
              timeout=timedelta(minutes=30),
          )
          machine.succeed("grep -qw 'panic=10' /proc/cmdline")

      with subtest("a new generation is armed with its tries"):
          machine.succeed("nix-env -p /nix/var/nix/profiles/system --set ${bad}")
          machine.succeed("${bad}/bin/switch-to-configuration boot")
          assert env("losos_trial") == "${baseNameOf bad}", env("losos_trial")
          assert env("losos_tries") == "2", env("losos_tries")
          assert env("losos_fallback") == "1>1", env("losos_fallback")

      with subtest("it fails the gate on each try and reboots itself"):
          machine.reboot()
          for start in range(3):
              machine.wait_for_console_text("reboot: Restarting system", timeout=timedelta(minutes=60))
          machine.wait_for_console_text("GNU GRUB", timeout=timedelta(minutes=10))
          drain_shell()

      with subtest("then GRUB starts the known good generation"):
          machine.wait_for_unit("multi-user.target", timeout=timedelta(minutes=60))
          machine.succeed('test "$(readlink -f /run/booted-system)" = "${good}"')
          assert env("losos_failed") == "${baseNameOf bad}", env("losos_failed")
          assert env("losos_tries") == "0", env("losos_tries")
          assert env("losos_good") == "${baseNameOf good}", env("losos_good")
    '';
}
