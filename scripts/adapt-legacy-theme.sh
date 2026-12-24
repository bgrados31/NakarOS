#!/usr/bin/env bash
# Copies a Quickshell+Hyprland theme and connects it to Nakar.Compat. Does not modify the original.
# Usage: adapt-legacy-theme.sh SOURCE DESTINATION
set -euo pipefail
[[ -d $1 && ! -e $2 ]] || { echo "Source does not exist or destination already exists" >&2; exit 2; }
cp -rL "$1" "$2"; chmod -R u+w "$2"
find "$2" -name '*.qml' -print0 | while IFS= read -r -d '' f; do
    sed -i 's/^import Quickshell\.Hyprland.*$/import Nakar.Compat/' "$f"
    if grep -q 'ToplevelManager\.' "$f"; then
        sed -i 's/\bToplevelManager\./NakarOS.ToplevelManager./g; 0,/^import Quickshell$/s//import Quickshell\nimport Nakar.Compat as NakarOS/' "$f"
    fi
done
