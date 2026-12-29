# A computer with NakarOS installed, as the installer would leave it, so the disc carries everything it will need:
# what is the same on every computer is already built, and the rest is made with the tools listed at the end.
# Tried without a connection by tests/installer.
{ pkgs, lib, sources }:
let
  # The same computer with the disk shared out by hand, in the other formats: what they add is also on the disc
  shared = computer.extendModules { modules = [ ({ lib, ... }: {
    fileSystems = { "/" = lib.mkForce { device = "/dev/disk/by-uuid/0"; fsType = "btrfs"; }; "/home" = { device = "/dev/disk/by-uuid/3"; fsType = "xfs"; }; "/data" = { device = "/dev/disk/by-uuid/4"; fsType = "xfs"; neededForBoot = true; }; };
    swapDevices = [ { device = "/dev/disk/by-uuid/5"; } ];
  }) ]; };
  own = shared.config.system.build;
  computer = import (pkgs.path + "/nixos/lib/eval-config.nix") {
    system = null;
    modules = [ "${sources}/nix/nakaros.nix" (pkgs.path + "/nixos/modules/installer/scan/not-detected.nix") ({ lib, ... }: {
      nixpkgs.hostPlatform = pkgs.stdenv.hostPlatform.system;
      boot = {
        loader.grub = { enable = true; efiSupport = true; device = "nodev"; configurationLimit = 6; };
        loader.efi = { canTouchEfiVariables = true; efiSysMountPoint = "/boot/efi"; };
        initrd.luks.devices.nakaros = { device = "/dev/disk/by-uuid/0"; allowDiscards = true; };
        initrd.availableKernelModules = [ "nvme" "xhci_pci" "ahci" ];
        kernelModules = [ "kvm-intel" ];
      };
      fileSystems = {
        "/" = { device = "/dev/mapper/nakaros"; fsType = "ext4"; };
        "/boot" = { device = "/dev/disk/by-uuid/1"; fsType = "ext4"; };
        "/boot/efi" = { device = "/dev/disk/by-uuid/2"; fsType = "vfat"; options = [ "fmask=0077" "dmask=0077" ]; };
      };
      hardware.cpu.intel.updateMicrocode = true;
      hardware.cpu.amd.updateMicrocode = true;
      networking.hostName = "nakaros";
      time.timeZone = "America/Lima";
      time.hardwareClockInLocalTime = true;
      i18n.defaultLocale = "es_PE.UTF-8";
      services.xserver.xkb.layout = "latam";
      console.keyMap = "la-latin1";
      services.displayManager.autoLogin = { enable = true; user = "person"; };
      users.users.person = { isNormalUser = true; extraGroups = [ "networkmanager" "wheel" ]; };
      system.stateVersion = lib.trivial.release;
    }) ];
  };
  inherit (computer.config.system) build;
  start = lib.attrValues computer.config.boot.initrd.systemd.contents ++ lib.attrValues shared.config.boot.initrd.systemd.contents;
in {
  inherit computer;
  # The pieces, not the whole: its last step depends on the person, and its boot image would take room for nothing
  parts = [ build.etc computer.config.system.path shared.config.system.path (pkgs.writeText "nakaros-start" (lib.concatMapStringsSep "\n" (c: toString (c.source or "")) start)) ]
    ++ map (d: d.inputDerivation) [ build.toplevel build.etc build.initialRamdisk computer.config.system.path own.toplevel own.etc own.initialRamdisk shared.config.system.path ]
    ++ (with pkgs; [
      kmod.dev libxslt.bin lndir nukeReferences getconf emptyDirectory      # tools for the last step
      microcode-intel microcode-amd
      grub2 grub2_efi os-prober efibootmgr gawk      # the boot menu, on computers with and without UEFI
    ]);
}
