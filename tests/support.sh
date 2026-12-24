#!/usr/bin/env bash
# Python with what the tests need and ffmpeg, from the same nixpkgs as the project. Prints the folder of the programs.
set -euo pipefail
cd "$(dirname "$0")/.."
echo "$(nix build --no-link --print-out-paths --impure --expr '
  with (builtins.getFlake (toString ./.)).inputs.nixpkgs.legacyPackages.${builtins.currentSystem};
  buildEnv { name = "nakar-tests"; paths = [ (python3.withPackages (p: with p; [ numpy pillow opencv4 dbus-next ])) ffmpeg ]; }')/bin"
