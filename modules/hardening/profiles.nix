# The settings each eval check in checks.nix evaluates: the defaults, the
# baseline off, and the shapes LosOS, Desktop and a Halium build use.
{
  defaults = {
    losos.common.hardening.enable = true;
  };
  off = { };
  appliance = {
    losos.common.hardening = {
      enable = true;
      iommu.disableEarlyPciDma = true;
      iommu.amdForceIsolation = true;
    };
  };
  desktop = {
    losos.common.hardening = {
      enable = true;
      commandLine = {
        memory = false;
        disableDebugfs = false;
        cpuMitigations = false;
      };
      moduleSignatures.enforce = true;
      lockdown = "integrity";
      kernelImage.protect = false;
      kernelImage.pageTableIsolation = false;
      sysctls = false;
      network.enable = false;
      modules.blocked = [ ];
      malloc = {
        enable = true;
        preloadFrom = "package";
      };
    };
  };
  halium = {
    losos.common.hardening = {
      enable = true;
      commandLine.enable = false;
      malloc = {
        enable = true;
        preloadFrom = "package";
        deviceKernel = true;
      };
    };
  };
  optIns = {
    losos.common.hardening = {
      malloc.enable = true;
      apparmor.enable = true;
      nosmt.enable = true;
      usbguard.enable = true;
      network.reversePathFilter = 1;
    };
  };
  signed = {
    losos.common.hardening.moduleSignatures.embedCertificates = true;
  };
  signedBaseline = {
    losos.common.hardening = {
      enable = true;
      moduleSignatures.embedCertificates = true;
    };
  };
  closed = {
    losos.common.hardening = {
      enable = true;
      network.reversePathFilter = 1;
      userNamespaces = false;
    };
  };
}
