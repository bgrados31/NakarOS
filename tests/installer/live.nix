# The live disc as a virtual machine: the same system, reading its programs from this computer instead of from an image.
{ lib, ... }: {
  virtualisation = {
    memorySize = 5120; cores = 6; diskSize = 2048; useEFIBoot = true;
    qemu.options = [ "-vga none" "-device virtio-vga,xres=1280,yres=800" ];
  };
}
