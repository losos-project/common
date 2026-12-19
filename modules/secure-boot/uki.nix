# The unified kernel image and the EFI system partition image the medium
# carries: the UKI with the squashfs hash in its command line, and the ESP
# with the UKI as the removable loader plus the public certificate when one
# is committed.
{
  config,
  lib,
  pkgs,
  modulesPath,
}:

let
  cfg = config.losos.common.secureBoot;

  kernelFile = "${config.boot.kernelPackages.kernel}/${config.system.boot.loader.kernelFile}";
  initrdFile = "${config.system.build.initialRamdisk}/${config.system.boot.loader.initrdFile}";

  # The medium's system image, built once here so its hash can go into the
  # UKI; make-iso9660-image gets it as a plain file at the path it would
  # have put its own.
  squashfs = pkgs.callPackage "${modulesPath}/../lib/make-squashfs.nix" {
    fileName = "nix-store";
    storeContents = config.isoImage.storeContents;
    comp = config.isoImage.squashfsCompression;
  };

  # The same line GRUB and syslinux boot the medium with (iso-image.nix's
  # menu builders): the toplevel's init plus every kernel parameter,
  # which on the ISO includes `root=LABEL=<volumeID>` for stage 1 to find
  # the squashfs. Plus the squashfs's hash, filled in by the UKI build.
  cmdline = "init=${config.system.build.toplevel}/init ${toString config.boot.kernelParams}";

  mediumHashParam = cfg.mediumHashParam;

  # What `bootctl status` and a UKI-aware boot menu show for the medium.
  # IMAGE_ID is also the byte string a tampered-copy test flips: it
  # occurs in the UKI's .osrel section and nowhere else in the ISO outside
  # the (compressed) squashfs.
  osRelease = pkgs.writeText "losos-installer-os-release" ''
    NAME="LosOS"
    ID=losos
    IMAGE_ID=losos-installer
    IMAGE_VERSION="${config.system.nixos.label}"
    PRETTY_NAME="LosOS installer ${config.system.nixos.label}"
  '';

  # The picture systemd-stub shows while the kernel loads, from the
  # live-branding module; signed with the rest of the UKI.
  splash = config.system.build.bootSplash or null;

  uki =
    pkgs.runCommand "losos-installer-uki"
      {
        nativeBuildInputs = [ pkgs.systemdUkify ];
        # Shown by `losos-sign-iso --show` and the test's log.
        passthru = {
          inherit cmdline osRelease;
        };
      }
      ''
        hash=$(sha256sum ${squashfs} | cut -d' ' -f1)
        ukify build \
          --stub=${pkgs.systemd}/lib/systemd/boot/efi/linuxx64.efi.stub \
          --linux=${kernelFile} \
          --initrd=${initrdFile} \
          --cmdline=${lib.escapeShellArg cmdline}" ${mediumHashParam}=$hash" \
          --os-release=@${osRelease} \
          ${lib.optionalString (splash != null) "--splash=${splash}"} \
          --uname=${config.boot.kernelPackages.kernel.modDirVersion} \
          --output=$out
      '';

  # The committed certificate file is comment-only until the key ceremony
  # has run; then the medium ships no certificate rather than an empty
  # file.
  certLines =
    if cfg.certFile == null then [ ] else lib.splitString "\n" (builtins.readFile cfg.certFile);
  haveCert = lib.any (l: l == "-----BEGIN CERTIFICATE-----") certLines;
  certFile = if cfg.certFile == null then "" else toString cfg.certFile;

  # The EFI system partition image: the UKI as the removable-media loader,
  # and the public certificate beside it. Built the way iso-image.nix
  # builds its own (fixed dates, fixed volume id, sorted mcopy) so the ISO
  # stays reproducible — plus the slack the in-place signing needs.
  efiImg =
    pkgs.runCommand "losos-efi-image_eltorito"
      {
        nativeBuildInputs = [
          pkgs.buildPackages.mtools
          pkgs.buildPackages.libfaketime
          pkgs.buildPackages.dosfstools
        ]
        ++ lib.optional haveCert pkgs.buildPackages.openssl;
        strictDeps = true;
      }
      ''
        mkdir ./contents && cd ./contents
        mkdir -p ./EFI/BOOT ./EFI/${cfg.efiDirName}
        cp ${uki} ./EFI/BOOT/BOOTX64.EFI
        ${lib.optionalString haveCert ''
          # Firmware "enroll from file" dialogs want DER; people want PEM.
          openssl x509 -in ${certFile} -outform DER -out ./EFI/${cfg.efiDirName}/${cfg.certName}.cer
          openssl x509 -in ${certFile} -out ./EFI/${cfg.efiDirName}/${cfg.certName}.pem
        ''}
        find . -exec touch --date=2000-01-01 {} +

        usage_size=$(( $(du -s --block-size=1M --apparent-size . | tr -cd '[:digit:]') * 1024 * 1024 ))
        # FAT overhead, plus 8 MiB so losos-sign-iso can write the signed
        # UKI (a few KiB larger) over the unsigned one without running out
        # of clusters.
        image_size=$(( ($usage_size * 110) / 100 + 8 * 1024 * 1024 ))
        block_size=$((1024*1024))
        image_size=$(( ($image_size / $block_size + 1) * $block_size ))
        echo "Usage size: $usage_size"
        echo "Image size: $image_size"
        truncate --size=$image_size "$out"
        mkfs.vfat --invariant -i 4c6f536f -n LOSOSEFI "$out"

        for d in $(find EFI -type d | sort); do
          faketime "2000-01-01 00:00:00" mmd -i "$out" "::/$d"
        done
        for f in $(find EFI -type f | sort); do
          mcopy -pvm -i "$out" "$f" "::/$f"
        done
        fsck.vfat -vn "$out"
      '';
in
{
  inherit
    uki
    efiImg
    squashfs
    mediumHashParam
    ;
}
