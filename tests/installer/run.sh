#!/usr/bin/env bash
# Installs NakarOS for real on pretend computers (QEMU with KVM) and starts them afterwards. It never touches this one.
# LIVE=disc.iso tries the real image, plugged in as a USB stick, instead of a machine that is quicker to make.
# `update` goes on its own: RELEASE=folder of an invented version (tests/versions/invented.sh).
# Usage: run.sh OUTPUT [CASE…]     Without cases, all of them, two at a time. Each one leaves up to 9 GB in OUTPUT, deleted when it passes.
set -euo pipefail
mkdir -p "$1"; output=$(realpath "$1"); shift; cd "$(dirname "$0")/../.."
PATH=$(nix build --no-link --print-out-paths --impure --expr '(import ./tests/nixpkgs.nix).legacyPackages.x86_64-linux.python3')/bin:$PATH
live=${LIVE:-$(nix build .#probe-installer --no-link --print-out-paths)}
# From the person's service manager: some editors run their terminal inside a sandbox that hides part of /nix/store
one() {
    local r=0; systemd-run --user --wait --pipe --collect --quiet -p LimitNOFILE=524288 -p RuntimeMaxSec="${LIMIT:-900}" -p WorkingDirectory="$PWD" \
        env PATH="$PATH" ${ENGINE:+"ENGINE=$ENGINE"} ${RELEASE:+"RELEASE=$RELEASE"} python3 -u tests/installer/run.py "$live" "$output" "$1" >"$output/$1.txt" 2>&1 || r=$?
    cat "$output/$1.txt"; if ((r == 0)); then rm -f -- "${output:?}/$1.qcow2" "${output:?}/$1.qcow2.vars"; fi; return "$r"
}
export output live; export -f one
printf '%s\n' "${@:-look beside erase replace other own tight old}" | tr ' ' '\n' | xargs -P "${PARALLEL:-2}" -I{} bash -c 'one {}'
