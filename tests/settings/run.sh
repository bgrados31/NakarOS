#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../language.sh"
cd "$(dirname "$0")"
source ../tools.sh
with python3
py=$(nix build --no-link --print-out-paths --impure --expr '
  let pkgs = (builtins.getFlake (toString ../..)).inputs.nixpkgs.legacyPackages.x86_64-linux;
  in pkgs.python3.withPackages (p: [ p.dbus-next ])')
export PATH="$py/bin:/run/current-system/sw/bin:$PATH"
python3 contract.py
python3 run.py
