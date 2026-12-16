# Module signatures enforced by a kernel image that carries the certificate
# of every module the system installs (`moduleSignatures.embedCertificates`
# in options.nix). nixpkgs signs each module as it installs it but leaves the
# kernel image with no certificates, so this links the compiled kernel a
# second time with the certificates of `system.modulesTree` in it. It is the
# method LosOS Desktop uses; that system's UKI wiring stays there.
{
  config,
  lib,
  options,
  pkgs,
  ...
}:

let
  cfg = config.losos.common.hardening;
  on = cfg.moduleSignatures.embedCertificates;
  inherit (config.system.boot.loader) kernelFile;
  inherit (config.boot) kernelPackages;

  image = kernelPackages.rebuildImage {
    target = kernelFile;
    inherit (config.system) modulesTree;
  };
  kernelPath = "${image}/${kernelFile}";

  # nixpkgs writes the bootspec after systemBuilderCommands, from the plain
  # kernel's path, and systemd-boot installs the kernel the bootspec names.
  # The writer is nixpkgs' own, followed by the one field replaced.
  bootspec = "$out/${config.boot.bootspec.filename}";
in
{
  config = lib.mkIf on {
    # The baseline's command line module writes the parameter when it is on;
    # without it, this does.
    losos.common.hardening.moduleSignatures.enforce = lib.mkDefault true;
    boot.kernelParams = lib.mkIf (!(cfg.enable && cfg.commandLine.enable)) [ "module.sig_enforce=1" ];

    assertions = [
      {
        assertion = config.boot.kernel.enable;
        message = "losos.common.hardening.moduleSignatures.embedCertificates needs a kernel this system boots (boot.kernel.enable)";
      }
      {
        assertion = (kernelPackages.kernel.configfile.structuredConfig.MODULE_SIG.tristate or null) == "y";
        message = "losos.common.hardening.moduleSignatures.embedCertificates needs a kernel whose structured config sets CONFIG_MODULE_SIG=y";
      }
    ];

    system.build.kernelImage = kernelPath;

    system.systemBuilderCommands = lib.mkAfter ''
      ln -sf ${kernelPath} $out/kernel
    '';

    boot.bootspec.writer = lib.mkForce ''
      ${options.boot.bootspec.writer.default}
      ${pkgs.buildPackages.jq}/bin/jq --arg kernel ${kernelPath} \
        '."org.nixos.bootspec.v1".kernel = $kernel' ${bootspec} > ${bootspec}.new
      mv ${bootspec}.new ${bootspec}
    '';
  };
}
