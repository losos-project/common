# Limine reads FAT but never writes it, so it cannot spend a try. The
# initrd does, as its first job once the disk is there: losos-boot-count
# renames the started UKI from +<left>-<done> to +<left-1>-<done+1> and
# changes limine.conf to match, before the initrd looks for /usr. A start that dies
# after that point has been counted, and one that runs out of tries goes
# behind the older UKI in the menu. losos-boot-bless removes the counter
# after boot-complete.target.
{
  config,
  lib,
  pkgs,
  ...
}:

let
  cfg = config.losos.common.bootAssessment;
  programs = import ./programs.nix { inherit pkgs; };
  environment = {
    BOOT_ENTRY_NAME = cfg.limine.entryName;
  };
in
lib.mkIf (cfg.enable && cfg.loader == "limine") {
  assertions = [
    {
      assertion = cfg.limine.entryName != null;
      message = "losos.common.bootAssessment.loader is limine, which needs limine.entryName.";
    }
  ];

  # Loaded on demand when the counter mounts the ESP. supportedFilesystems
  # would add them only where the system itself declares vfat.
  boot.initrd.availableKernelModules = [
    "vfat"
    "nls_cp437"
    "nls_iso8859-1"
  ];
  boot.initrd.systemd.storePaths = [ programs.count ];

  boot.initrd.systemd.services.losos-boot-count = {
    description = "Spend one try of the UKI Limine started";
    wantedBy = [ "initrd.target" ];
    after = [ "systemd-udev-trigger.service" ];
    before = [
      "initrd.target"
      "initrd-switch-root.target"
    ];
    conflicts = [ "initrd-switch-root.target" ];
    environment =
      environment
      // lib.optionalAttrs (cfg.limine.partitionParameter != null) {
        BOOT_PARTITION_PARAMETER = cfg.limine.partitionParameter;
      };
    # Not stopped by an isolate to emergency.target: a /usr that cannot be
    # found must still cost a try.
    unitConfig = {
      DefaultDependencies = false;
      IgnoreOnIsolate = true;
    };
    serviceConfig = {
      Type = "oneshot";
      RemainAfterExit = true;
      ExecStart = lib.getExe programs.count;
    };
  };

  # As systemd-bless-boot.service is wired: after boot-complete.target,
  # pulled in early so a boot that never gets there leaves it queued.
  systemd.services.losos-boot-bless = {
    description = "Mark the UKI Limine started as good";
    wantedBy = [ "basic.target" ];
    requires = [ "boot-complete.target" ];
    after = [
      "local-fs.target"
      "boot-complete.target"
    ];
    conflicts = [ "shutdown.target" ];
    before = [ "shutdown.target" ];
    path = [ config.systemd.package ];
    environment =
      environment
      // lib.optionalAttrs (cfg.limine.menuCommand != null) {
        BOOT_MENU_COMMAND = cfg.limine.menuCommand;
      };
    unitConfig.DefaultDependencies = false;
    serviceConfig = {
      Type = "oneshot";
      RemainAfterExit = true;
      ExecStart = lib.getExe programs.bless;
    };
  };
}
