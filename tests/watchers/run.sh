#!/usr/bin/env bash
# Runs the comparative tests for `nakar watcher` against the original Python scripts.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../language.sh"

root_repo=$(cd "$(dirname "$0")/../.." && pwd)
target_dir=${CARGO_TARGET_DIR:-/tmp/nakar-target-watchers}
profile=${NAKAR_PROFILE:-debug}

# Locate python3 and ffmpeg in PATH or in /nix/store if not in PATH.
py=$(command -v python3 2>/dev/null || ls /nix/store/*-python3-3.*/bin/python3 2>/dev/null | head -n 1 || true)
if [[ -z $py ]]; then
    echo "python3 not found to compare against the original scripts" >&2
    exit 1
fi
if ! command -v ffmpeg >/dev/null 2>&1; then
    ff=$(ls /nix/store/*-ffmpeg*/bin/ffmpeg 2>/dev/null | head -n 1 || true)
    [[ -n $ff ]] && export PATH="$(dirname "$ff"):$PATH"
fi

cargo_flags=()
[[ $profile == release ]] && cargo_flags+=(--release)

if [[ -n ${NAKAR_BIN:-} ]]; then
    watcher_json="[\"$NAKAR_BIN\", \"watcher\"]"
elif [[ -x $target_dir/$profile/nakar ]]; then
    watcher_json="[\"$target_dir/$profile/nakar\", \"watcher\"]"
else
    if (cd "$root_repo" && nix develop -c env CARGO_TARGET_DIR="$target_dir" \
        cargo build --manifest-path rust/Cargo.toml -p nakar "${cargo_flags[@]}" >/dev/null 2>&1); then
        watcher_json="[\"$target_dir/$profile/nakar\", \"watcher\"]"
    else
        (cd "$root_repo" && nix develop -c env CARGO_TARGET_DIR="$target_dir" \
            cargo build --manifest-path rust/Cargo.toml -p nakar-watchers --example nakar-watcher "${cargo_flags[@]}")
        watcher_json="[\"$target_dir/$profile/examples/nakar-watcher\"]"
    fi
fi

export NAKAR_WATCHER_CMD=$watcher_json
exec "$py" "$root_repo/tests/watchers/run.py"
