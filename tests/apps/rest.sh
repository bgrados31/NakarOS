#!/usr/bin/env bash
# Every open idle app stops redrawing, except the blinking cursor: that saves battery. Usage: rest.sh THEME OUTPUT [APP…]      NAKAR_BIN as in session.sh
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../language.sh"; screens
theme=$(realpath "$1"); mkdir -p "$2"; out=$(realpath "$2"); shift 2; cd "$(dirname "$0")"
apps=("$@"); [[ $# -gt 0 ]] || for d in ../../apps/*/shell.qml; do d=${d%/*}; apps+=("${d##*/}"); done
for a in "${apps[@]}"; do
    while (( $(jobs -rp | wc -l) >= 5 )); do wait -n || true; done
    { cat common.sh; echo 'measure_frames; start; sleep 7; frames "'"$a"' en reposo" 4; photo reposo'; } | ./session.sh "$a" "$theme" "$out/$a" >"$out/$a.txt" 2>&1 &
done
wait
for a in "${apps[@]}"; do grep -h ' en reposo ' "$out/$a.txt" || echo "  ✘ $a: did not reach the end"; done | tee "$out/resumen.txt"
! grep -q '✘' "$out/resumen.txt"
