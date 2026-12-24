# The boot menu in a virtual machine with another system on another disk, each with its own boot partition, like dual-booting with Windows.
# nix build .#probe-boot
{ testers, runCommand, grub2_efi }:
let
  # Stands in for Windows: os-prober checks that this file and its "BCD" exist. When opened it writes a line to the screen.
  windows = runCommand "windows-de-lie" { nativeBuildInputs = [ grub2_efi ]; } ''
    printf 'terminal_output console\necho "ESTO HACE DE WINDOWS"\nsleep 60\n' >g.cfg
    grub-mkstandalone -O x86_64-efi -o $out "boot/grub/grub.cfg=g.cfg"
  '';
in testers.runNixOSTest {
  name = "nakaros-boot";
  nodes.machine = { pkgs, lib, ... }: {
    imports = [ ../../nix/boot.nix ];
    virtualisation = { useBootLoader = true; useEFIBoot = true; efi.keepVariables = true; emptyDiskImages = [ { size = 300; driveConfig.deviceExtraOpts.bootindex = "9"; } ]; memorySize = 1500; qemu.options = [ "-vga none" "-device virtio-vga,xres=1280,yres=800" ]; };
    system.nixos.distroName = "NakarOS";
    i18n.defaultLocale = "es_ES.UTF-8";
    boot.loader.grub = { enable = true; efiSupport = true; device = "nodev"; };
    boot.loader.efi.canTouchEfiVariables = true;
    boot.loader.timeout = lib.mkForce 8;
    environment.systemPackages = [ pkgs.parted pkgs.dosfstools ];
    environment.etc."windows.efi".source = windows;
  };
  # The startup screen, without a boot loader: there the graphics card is always card0, the one Plymouth opens when started by hand
  nodes.splash = {
    imports = [ ../../nix/brand.nix ];
    i18n.defaultLocale = "es_ES.UTF-8";
    virtualisation = { memorySize = 1500; qemu.options = [ "-vga none" "-device virtio-vga,xres=1280,yres=800" ]; };
  };
  testScript = builtins.readFile ./script.py;
}
