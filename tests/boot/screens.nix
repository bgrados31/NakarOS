# The startup and shutdown screens of a theme, in a virtual machine: a person's theme leaves them prepared and the computer draws them by itself.
# nix build .#probe-screens
{ testers, runCommand, imagemagick, writeText, callPackage }:
let
  theme = runCommand "theme" { nativeBuildInputs = [ imagemagick ]; } ''
    mkdir -p $out/boot
    magick -size 640x360 xc:'#c81e78' $out/boot/back.png
    magick -size 200x200 xc:'#1ec850' $out/boot/one.png
    magick -size 200x200 xc:'#1e50c8' $out/boot/two.png
    magick -size 640x360 xc:'#1eb4c8' $out/boot/bye.png
    magick -size 640x360 xc:'#c8b41e' $out/left.png
    cp ${writeText "theme.json" (builtins.toJSON {
      api = 1; name = "Probe";
      moments = {
        boot = { color = "#000000"; hold = 4; layers = [ { image = "boot/back.png"; fit = "cover"; } { frames = [ "boot/one.png" "boot/two.png" ]; play = 2; } ]; };
        off = { layers = [ { image = "boot/bye.png"; fit = "cover"; fade = 0.2; } { from = "leave"; fit = "cover"; } ]; };
      };
    })} $out/theme.json
  '';
in testers.runNixOSTest {
  name = "nakaros-screens";
  extraPythonPackages = p: [ p.pillow ];
  nodes.machine = {
    imports = [ ../../nix/brand.nix ../../nix/screens.nix ];
    virtualisation = { memorySize = 1500; qemu.options = [ "-vga none" "-device virtio-vga,xres=1280,yres=800" ]; };
    boot.kernelParams = [ "plymouth.ignore-serial-consoles" ];
    boot.initrd.kernelModules = [ "virtio_gpu" ];
    users.users.ana = { isNormalUser = true; uid = 1000; extraGroups = [ "wheel" ]; };
    services.getty.autologinUser = "ana";
    security.polkit.enable = true;
    environment.systemPackages = [ (callPackage ../../nix/nakar.nix { }) ];
    environment.etc."probe".source = theme;
    # So that turning off takes what it takes on a real computer
    systemd.services.slow = { wantedBy = [ "multi-user.target" ]; serviceConfig = { Type = "oneshot"; RemainAfterExit = true; ExecStart = "/run/current-system/sw/bin/true"; ExecStop = "/run/current-system/sw/bin/sleep 4"; }; };
  };
  testScript = builtins.readFile ./screens.py;
}
