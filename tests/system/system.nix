# All of NakarOS in a virtual machine: boot, login, desktop, shortcuts, and apps. See run.sh.
# Split across machines (`part`: "keys", "life", "settings" or "finger") so that they can run at the same time.
{ testers, lib, part, script ? ./script.py }:
testers.runNixOSTest {
  name = "nakaros-${part}";
  node.pkgsReadOnly = false;      # nakaros.nix changes two packages
  nodes.machine = { pkgs, ... }: {
    imports = [ ../../nix/nakaros.nix ];
    virtualisation = { memorySize = 4096; cores = 4; diskSize = 4096; restrictNetwork = true; qemu.options = [ "-vga none" "-device virtio-vga,xres=1600,yres=900" ]; };
    users.users.ana = { isNormalUser = true; description = "Ana"; password = "ana"; uid = 1000; extraGroups = [ "wheel" "networkmanager" ]; };
    i18n.defaultLocale = "es_ES.UTF-8";
    console.keyMap = "es";
    services.xserver.xkb.layout = "es";
    time.timeZone = "America/Bogota";
    # A made-up reader, the one libfprint brings for its own tests: a finger is a word written in its socket
    environment.systemPackages = lib.optional (part == "finger") pkgs.socat;
    systemd.services.fprintd = lib.mkIf (part == "finger") {
      environment.FP_VIRTUAL_DEVICE = "/run/fprintd/reader";
      serviceConfig = { RuntimeDirectory = "fprintd"; ExecStart = [ "" "${pkgs.fprintd}/libexec/fprintd -t" ]; };
    };
  };
  testScript = "PART = \"${part}\"\n" + builtins.readFile script;
}
