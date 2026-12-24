# The service on a booted system: an unprivileged person restarts a unit
# through it once polkit allows that, is refused without it, and cannot
# reach systemd past it.
{ self }:

{
  name = "system-control";

  nodes.machine =
    { pkgs, ... }:
    {
      imports = [ self.nixosModules.system-control ];
      losos.common.systemControl = {
        enable = true;
        exclusive = true;
        neverStop = [ "guard.service" ];
      };
      users.users.alice = {
        isNormalUser = true;
        # Not wheel: only what the rule below says.
        group = "users";
      };
      users.users.bob.isNormalUser = true;
      # An administrator at a text console, with no desktop to ask them.
      users.users.carol = {
        isNormalUser = true;
        extraGroups = [ "wheel" ];
        password = "correct-horse";
      };
      services.getty.autologinUser = "carol";
      systemd.services.counted = {
        wantedBy = [ "multi-user.target" ];
        serviceConfig = {
          ExecStart = "${pkgs.coreutils}/bin/sleep infinity";
          # Each start leaves a line.
          ExecStartPre = "${pkgs.runtimeShell} -c 'echo start >> /tmp/counted'";
          PrivateTmp = false;
        };
      };
      # A protection that has to stay up.
      systemd.services.guard = {
        wantedBy = [ "multi-user.target" ];
        serviceConfig = {
          ExecStart = "${pkgs.coreutils}/bin/sleep infinity";
          ExecReload = "${pkgs.coreutils}/bin/true";
        };
      };
      security.polkit.extraConfig = ''
        polkit.addRule(function (action, subject) {
          if (action.id === "org.losos1.system.manage-units" && subject.user === "alice") {
            return polkit.Result.YES;
          }
          return polkit.Result.NOT_HANDLED;
        });
      '';
    };

  testScript = ''
    machine.wait_for_unit("multi-user.target")
    machine.wait_for_unit("counted.service")

    with subtest("a person polkit allows restarts a unit"):
        machine.succeed("su alice -c 'losos-system restart counted'")
        machine.wait_until_succeeds("test $(wc -l < /tmp/counted) -eq 2")

    with subtest("a person it does not allow is refused"):
        machine.fail("su bob -c 'losos-system restart counted'")
        assert machine.succeed("wc -l < /tmp/counted").strip() == "2"

    with subtest("a name that is not a unit is refused before the bus"):
        machine.fail("su alice -c 'losos-system restart ../x'")

    with subtest("systemd cannot be reached past the service"):
        machine.fail("su alice -c 'systemctl restart counted'")
        machine.fail("su alice -c 'systemctl start debug-shell'")

    with subtest("no root shell is started, whoever polkit allows to manage units"):
        for unit in ["debug-shell", "emergency.target", "emergency", "rescue.target", "rescue"]:
            machine.fail(f"su alice -c 'losos-system start {unit}'")
        for unit in ["debug-shell", "emergency", "rescue"]:
            machine.fail(f"systemctl is-active {unit}.service")

    with subtest("a unit that has to stay up is not stopped, by root's own call either"):
        machine.wait_for_unit("guard.service")
        pid = machine.succeed("systemctl show -P MainPID guard")
        for verb in ["stop", "restart"]:
            for person in ["alice", "root"]:
                output = machine.fail(f"su {person} -c 'losos-system {verb} guard' 2>&1")
                assert "is not allowed on this system" in output, output
        for verb in ["start", "reload"]:
            machine.succeed(f"su alice -c 'losos-system {verb} guard'")
        assert machine.succeed("systemctl show -P MainPID guard") == pid

    with subtest("the bus starts the service on a call"):
        machine.succeed("su alice -c 'losos-system restart counted'")
        machine.wait_until_succeeds("test $(wc -l < /tmp/counted) -eq 3")
        machine.succeed("systemctl is-active losos-system.service")

    with subtest("an administrator at a terminal types the password there"):
        machine.succeed("dmesg -n 1")
        machine.wait_until_succeeds("pgrep -u carol -t tty1 bash")
        # Input that is a file, as when a command is handed one, asks as well.
        for verb, unit, redirect in [("restart", "counted", ""), ("reload", "guard", " < /dev/null")]:
            machine.send_chars(f"clear; losos-system {verb} {unit}{redirect} && touch /tmp/{verb}ed\n")
            machine.wait_until_tty_matches("1", rf"to {verb} {unit}\.service[\s\S]*Password:")
            machine.fail(f"test -e /tmp/{verb}ed")
            machine.send_chars("correct-horse\n")
            machine.wait_until_succeeds(f"test -e /tmp/{verb}ed")
  '';
}
