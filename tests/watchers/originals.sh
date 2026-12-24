#!/usr/bin/env bash
# Runs the original theme tests, unchanged, against the Rust pieces. They run in parallel: they do not interfere.
# Usage: NAKAR_BIN=… originales.sh FOLDER_OF_THE_USER_REPO     (python3 in PATH)
set -uo pipefail
repo=$(realpath "$1"); here=$(cd "$(dirname "$0")" && pwd); work=$(mktemp -d); trap 'rm -rf -- "$work"' EXIT
export NAKAR_BIN=$(realpath "${NAKAR_BIN:?}") PYTHONDONTWRITEBYTECODE=1 SRC=$here/puentes
pids=(); failures=0
for p in kills/qa_watch launcher/qa_texts; do python3 -I "$repo/tests/$p.py" >"$work/${p%/*}" 2>&1 & pids+=($!); done
for p in "${pids[@]}"; do wait "$p" || failures=1; done
cat "$work"/*; exit $failures
