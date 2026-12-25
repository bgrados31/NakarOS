# All of NakarOS in a virtual machine: boot, login, desktop, shortcuts, and apps. See run.sh.
# Split across machines (`part`: "keys", "life" or "settings") so that they can run at the same time.
{ testers, part, script ? ./script.py }:
testers.runNixOSTest {
  name = "nakaros-${part}";
  node.pkgsReadOnly = false;      # nakaros.nix changes two packages
  nodes.machine = {
    imports = [ ../../nix/nakaros.nix ];
    virtualisation = { memorySize = 4096; cores = 4; diskSize = 4096; restrictNetwork = true; qemu.options = [ "-vga none" "-device virtio-vga,xres=1600,yres=900" ]; };
    users.users.ana = { isNormalUser = true; description = "Ana"; password = "ana"; uid = 1000; extraGroups = [ "wheel" "networkmanager" ]; };
    i18n.defaultLocale = "es_ES.UTF-8";
    console.keyMap = "es";
    services.xserver.xkb.layout = "es";
    time.timeZone = "America/Bogota";
  };
  testScript = "PART = \"${part}\"\n" + builtins.readFile script;
}
