# App test helpers. Loaded at the start of each session's steps.
F=$HOME/material; cp -a "$MATERIAL" "$F"; chmod -R u+w "$F"
ok() { echo "  ✔ $1"; }
ko() { echo "  ✘ $1  ($2)"; }
si() { local n=$1; shift; if "$@"; then ok "$n"; else ko "$n" "$(st)"; fi; }
st() { probe st; }
# up to WAIT seconds (4) for the state to say PATTERN
check() { local i; for i in $(seq $((${3:-4} * 8))); do st | grep -q -- "$2" && { ok "$1"; return; }; sleep .1; done; ko "$1" "$(st)"; }
equal() { local i v; for i in $(seq 30); do v=$("${@:3}"); [ "$v" = "$2" ] && { ok "$1"; return; }; sleep .1; done; ko "$1" "$v"; }
open() { ipc open "$1" >/dev/null; sleep "${2:-.6}"; }
# waits for it to load and read the folder (at its cover there is nothing to read); if it does not arrive, says so instead of waiting on every check
begin() { start "${1:-}"; sleep "${2:-1}"; local i; for i in 1 2 3 4 5 6 7 8; do case "$(st)" in *'"home":true'*) return;; *'"ready":false'*) ;; "{"*) return;; esac; sleep .5; done; ko "the app loads" "$(grep -aE 'WARN|ERROR' "$OUT/app.log" | tail -5)"; exit; }
close() { kill "$Q" 2>/dev/null; wait "$Q" 2>/dev/null; }
# rule NAME: everything visible starts and ends on the same lines (docs/design-rules.md); waits for animations to finish
rule() { local i v; for i in 1 2 3 4 5 6 7 8 9 10; do v=$(quickshell ipc --pid "$Q" call rule measure 2>&1); [ -z "$v" ] && { ok "aligned: $1"; return; }; sleep .2; done; ko "aligned: $1" "$(tr '\n' '|' <<<"$v")"; }
alive() { kill -0 "$Q" 2>/dev/null; }
without_hidden() { [ -z "$(ls -A "$1" | grep '^\.')" ]; }
# How many times per second the window redraws: `measure_frames` before `start`, then `frames "what" LIMIT`
measure_frames() { export QT_LOGGING_RULES="qt.scenegraph.time.renderloop.debug=true"; }
frames() { local a=$(grep -c 'frame rendered' "$OUT/app.log"); sleep 3; local n=$((($(grep -c 'frame rendered' "$OUT/app.log") - a) / 3)); [ $n -le $2 ] && ok "$1 ($n per second)" || ko "$1" "$n per second"; }
