#!/usr/bin/env bash
# Tests of one app, each part on its own virtual desktop and all at once.
# Usage: run.sh APP THEME OUTPUT [PART…]      APP is a folder of tests/apps; NAKAR_BIN and FONTS as in session.sh
# OUTPUT gets, for each part, PART.txt with the whole result and PART/ with the captures.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../language.sh"; screens
app=$1 theme=$(realpath "$2"); mkdir -p "$3"; out=$(realpath "$3"); shift 3; cd "$(dirname "$0")"
# each face has its tests: the angular themes' one in APP/; the NakarOS one in APP/nacre/
cases=$app; [[ ! -d $app/nacre ]] || grep -q '"shape": *"angular"' "$theme/theme.json" || cases=$app/nacre
parts=("$@"); [[ $# -gt 0 ]] || parts=($(basename -s .steps "$cases"/*.steps))
if [[ -z ${NAKAR_INSIDE:-} ]]; then
    pkgs=$(nix eval --raw --impure --expr '(builtins.getFlake (toString ../../.)).inputs.nixpkgs.outPath')
    exec nix shell "$pkgs"#{exiv2,imagemagick,libjpeg_turbo,ffmpeg,python3,p7zip,libarchive,poppler-utils,wl-clipboard,qpdf,squashfsTools} -c env NAKAR_INSIDE=1 NAKAR_PDFIUM="$(nix build --no-link --print-out-paths "$pkgs#pdfium")/lib/libpdfium.so" bash ./run.sh "$app" "$theme" "$out" "${parts[@]}"
fi
export MATERIAL; MATERIAL=$(mktemp -d); trap 'rm -rf -- "$MATERIAL"' EXIT
export HOOK=$cases/hook.qml LIMIT=100
bash "$cases/material.sh" "$MATERIAL"
for p in "${parts[@]}"; do
    size=1400x860; [[ $cases = player ]] && size=1100x640; [[ $cases = player/nacre ]] && size=1280x820; [[ $p = sizes* ]] && size=1600x1050; [[ $cases = files && $p = sort ]] && size=1500x860
    while (( $(jobs -rp | wc -l) >= 12 )); do wait -n || true; done    # twelve desktops at once
    { cat common.sh; for c in common own; do [[ ! -f $cases/$c.sh ]] || cat "$cases/$c.sh"; done; cat "$cases/$p.steps"; echo 'echo "  · fin"'; } | SIZE=$size ./session.sh "$app" "$theme" "$out/$p" >"$out/$p.txt" 2>&1 &
done
wait
failures=0
for p in "${parts[@]}"; do
    echo "== $p: $(grep -c '✔' "$out/$p.txt") passed"
    grep -q '· fin' "$out/$p.txt" || { echo "  ✘ did not reach the end"; failures=1; }
    if grep '✘\|TypeError\|ReferenceError\|[Bb]inding loop\|Cannot assign\|is not a type\|Unable to assign' "$out/$p.txt" "$out/$p/app.log" -h; then failures=1; fi
done
exit $failures
