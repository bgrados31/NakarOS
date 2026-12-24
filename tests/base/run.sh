#!/usr/bin/env bash
# NakarOS desktop tests, each in its own virtual KWin and run in parallel. Usage: run.sh [CASE…]
# Each case is a file in steps/. OUTPUT=folder to keep the screenshots and logs.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../language.sh"; screens
cd "$(dirname "$0")"
out=${OUTPUT:-$(mktemp -d)}; mkdir -p "$out"; [[ -n ${OUTPUT:-} ]] || trap 'rm -rf -- "$out"' EXIT
cases=("$@"); [[ $# -gt 0 ]] || cases=($(cd steps && ls *.sh | sed 's/\.sh$//'))
one() { eval "$(sed -n 's/^# NEEDS: /export /p' "steps/$1.sh")"; bash session.sh "$out/$1" <"steps/$1.sh" >"$out/$1.txt" 2>&1; }
for c in "${cases[@]}"; do while (($(jobs -rp | wc -l) >= ${AT_ONCE:-5})); do wait -n; done; one "$c" & done; wait
bad=0
for c in "${cases[@]}"; do
    echo "── $c"; cat "$out/$c.txt"
    if grep -q '✘' "$out/$c.txt" || ! grep -q '✔' "$out/$c.txt"; then bad=$((bad + 1)); fi
done
echo; echo "$(cat "$out"/*.txt | grep -c '✔') passed, $(cat "$out"/*.txt | grep -c '✘') failed"; exit $bad
