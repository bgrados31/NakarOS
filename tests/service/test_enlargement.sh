#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../language.sh"; export LANG="$NAKAR_LANGUAGE" LC_ALL="$NAKAR_LANGUAGE" NAKAR_LANGUAGES
cd "$(dirname "$0")/../.."
PY_ENV=$(bash "$(git rev-parse --show-toplevel)/tests/support.sh")
deps=$(nix build --no-link --print-out-paths --impure --expr '
  let pkgs = (builtins.getFlake (toString ./.)).inputs.nixpkgs.legacyPackages.x86_64-linux;
  in pkgs.python3.withPackages (p: [ p.dbus-next ])')
export PATH="$deps/bin:$PY_ENV:/run/current-system/sw/bin:$PATH"
export NAKAR_BIN="${NAKAR_BIN:?path to the nakar program is missing}"
dbus-run-session --config-file=/run/current-system/sw/share/dbus-1/session.conf -- \
    python3 tests/service/test_enlargement.py
