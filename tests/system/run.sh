#!/usr/bin/env bash
# The whole of NakarOS in virtual machines (QEMU with KVM): login, session, shortcuts, applications, lock and recovery. It never touches this computer.
# Usage: run.sh OUTPUT [REVISION]     Leaves the pictures and one log per machine. Two machines run at the same time, and then the other two. PART=settings runs only that one.
# MACHINES=/nix/store/… uses machines already built, even if the folder has changed since.
# With REVISION it tests that commit and not what is half done in the folder.
set -euo pipefail
mkdir -p "$1"; output=$(realpath "$1"); cd "$(dirname "$0")/../.."
source=.; [[ -z ${2:-} ]] || source="git+file://$PWD?rev=$(git rev-parse "$2")"
machines=${MACHINES:-$(nix build "$source#probe-system" --no-link --print-out-paths)}
one() {
    local r=0 dir; mkdir -p "$output/$1"; dir=$(mktemp -d)
    TMPDIR=$dir XDG_RUNTIME_DIR=$dir timeout "${LIMIT:-300}" "$machines/$1/bin/nixos-test-driver" -o "$output/$1" >"$output/$1/log.txt" 2>&1 || r=$?
    rm -rf -- "${dir:?}"; sed -i 's/\x1b\[[0-9;]*m//g' "$output/$1/log.txt"
    if ((r)); then echo "  ✘ $1: see $output/$1/log.txt"; grep -m5 '^Exception\|Error:\|!!!' "$output/$1/log.txt" || true; else echo "  ✔ $1 in $(sed -n 's/.*test script finished in //p' "$output/$1/log.txt")"; fi
    return "$r"
}
r=0; [[ -z ${PART:-} ]] || { one "$PART"; exit; }
one keys & a=$!; one life & b=$!
wait "$a" || r=1; wait "$b" || r=1; one settings & a=$!; one finger & b=$!
wait "$a" || r=1; wait "$b" || r=1; exit "$r"
