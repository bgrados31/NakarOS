#!/usr/bin/env bash
# Evaluates variants and checks the sources the installer leaves on the computer.
set -euo pipefail
cd "$(dirname "$0")/.."
nix eval --impure --json --expr '
let
  flake = builtins.getFlake "git+file://${toString ./.}";
  inspect = name: machine:
    let
      cfg = machine.config;
      users = builtins.filter (u: (builtins.getAttr u cfg.users.users).isNormalUser) (builtins.attrNames cfg.users.users);
      kernel = cfg.boot.kernelPackages.kernel.name;
    in
      assert users == [ "nixos" ];
      assert cfg.networking.hostName == "nixos";
      assert cfg.zramSwap.enable && cfg.services.desktopManager.plasma6.enable;
      assert (builtins.match "linux-cachyos-lts-.*" kernel != null) == (name == "experimental");
      { inherit users kernel; image = cfg.image.fileName; };
in builtins.mapAttrs inspect flake.nixosConfigurations'
echo
# Only the disc has it: its own installer reads the sources from there
src=$(nix eval --raw '.#nixosConfigurations.standard.config.environment.etc."nakar/sources".source')
for f in nix/nakaros.nix nix/nakar.nix rust/Cargo.lock windows/order.cpp login/Main.qml nix/boot.nix brand/menu/theme.txt agents/nakaros/SKILL.md; do test -f "$src/$f"; done
for f in rust/target result themes/valorant compat README.md docs/img .git; do test ! -e "$src/$f"; done
if grep -rIE "($HOME|timeZone = \"America/Bogota|prime\.nix|@gmail\.com)" "$src"; then
    echo "Local data in installation sources" >&2
    exit 1
fi
# What gets installed is the same as what is on the disc: nothing needs to compile on the user's computer
export SOURCES="$src"
nix eval --impure --json --expr '
let
  f = builtins.getFlake "git+file://${toString ./.}";
  pkgs = f.inputs.nixpkgs.legacyPackages.x86_64-linux;
  de = n: (pkgs.callPackage (builtins.toPath (builtins.getEnv "SOURCES" + "/nix/${n}.nix")) {}).outPath;
in assert de "nakar" == f.packages.x86_64-linux.nakar.outPath; assert de "windows" == f.packages.x86_64-linux.nakar-windows.outPath; de "nakar"'
echo
