# How the initrd opens the persistent volume (persist.encryption.unlock),
# and the LVM activation an LVM pool needs before cryptsetup looks for it.
# Only for the system that boots from the layout: with disko.enableConfig
# off (an installer that formats it) there is no volume to open.
{ config, lib, ... }:

let
  cfg = config.losos.common.disko;
  encryption = cfg.persist.encryption;
  inherit (encryption) unlock;
  initrdKey = "/crypto_keyfile.bin";
in
{
  config = lib.mkIf (cfg.enable && config.disko.enableConfig) (
    lib.mkMerge [
      (lib.mkIf (encryption.enable && unlock == "tpm2") {
        boot.initrd.systemd.tpm2.enable = true;
      })
      # Not disko's settings.keyFile: disko formats with that in preference
      # to passwordFile, and the initrd's copy never exists on the installer.
      (lib.mkIf (encryption.enable && unlock == "keyFile") {
        boot.initrd.secrets.${initrdKey} = encryption.passwordFile;
        boot.initrd.luks.devices.${encryption.name}.keyFile = initrdKey;
      })
      # With the systemd initrd this also puts lvm2 in the initrd, which
      # activates the volume group before cryptsetup opens the volume.
      (lib.mkIf (cfg.persist.pool == "lvm") { services.lvm.enable = true; })
    ]
  );
}
