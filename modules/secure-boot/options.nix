# The options of the Secure Boot installer medium, under
# losos.common.secureBoot: the certificate to ship on the ESP and the
# names the medium uses for it and its hash parameter.
{ lib, ... }:

let
  inherit (lib) mkEnableOption mkOption types;
in
{
  options.losos.common.secureBoot = {
    enable = mkEnableOption ''
      the unified kernel image for the installer medium's UEFI boot: the
      UKI left unsigned for `losos-sign-iso` to sign in place, and a
      stage-1 check of the system image against the signed hash'';

    certFile = mkOption {
      type = types.nullOr types.path;
      default = null;
      description = ''
        The public certificate placed on the ESP as
        `EFI/<efiDirName>/<certName>.{cer,pem}` for firmware enrollment.
        The file is read when the system is evaluated; a comment-only or
        absent value ships no certificate.
      '';
    };

    efiDirName = mkOption {
      type = types.str;
      default = "losos";
      description = ''
        The directory under `EFI/` holding the medium's certificate files.
      '';
    };

    certName = mkOption {
      type = types.str;
      default = "losos-secure-boot";
      description = ''
        The file name, without extension, of the certificate on the ESP:
        `<certName>.cer` and `<certName>.pem`.
      '';
    };

    mediumHashParam = mkOption {
      type = types.str;
      default = "losos.medium.sha256";
      description = ''
        The kernel command line parameter carrying the system image's
        SHA-256. The verification unit is conditioned on it and reads the
        expected hash from it.
      '';
    };
  };
}
