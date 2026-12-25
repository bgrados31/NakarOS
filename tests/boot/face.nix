# The sign-in screen of a theme, in a virtual machine: a person asks, an administrator says yes and the copy is what was asked for.
# nix build .#probe-face
{ lib, testers, callPackage }:
testers.runNixOSTest {
  name = "nakaros-face";
  nodes.machine = {
    imports = [ ../../nix/face.nix ];
    virtualisation.memorySize = 1200;
    users.users.ana = { isNormalUser = true; uid = 1000; };
    users.users.root = { password = "secret"; hashedPasswordFile = lib.mkForce null; };
    services.getty.autologinUser = "ana";
    security.polkit.enable = true;
    environment.systemPackages = [ (callPackage ../../nix/nakar.nix { }) ];
    environment.etc."probe".source = ../base/drawn;
  };
  testScript = builtins.readFile ./face.py;
}
