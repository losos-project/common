# How the initrd opens the persistent volume (persist.encryption.unlock),
# and the LVM activation an LVM pool needs before cryptsetup looks for it.
{ config, lib, ... }:

let
  cfg = config.losos.common.disko;
  encryption = cfg.persist.encryption;
  inherit (encryption) unlock;
  initrdKey = "/crypto_keyfile.bin";
in
{
  config = lib.mkIf cfg.enable (
    lib.mkMerge [
      (lib.mkIf (encryption.enable && unlock == "tpm2") {
        boot.initrd.systemd.tpm2.enable = true;
        boot.initrd.luks.devices.${encryption.name}.crypttabExtraOpts = [ "tpm2-device=auto" ];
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
