#!/usr/bin/env bash
# Full tests for `nakar library` in a fake HOME (without touching the real system).
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../language.sh"

root_repo=$(cd "$(dirname "$0")/../.." && pwd)
target_dir=${CARGO_TARGET_DIR:-/tmp/nakar-target-library}
tests_bin=$(bash "$(git rev-parse --show-toplevel)/tests/support.sh")
export PATH="$tests_bin:$PATH"

bin=${NAKAR_BIN:-$target_dir/release/nakar}
if [[ ! -x $bin ]]; then
    (cd "$root_repo" && nix develop -c env CARGO_TARGET_DIR="$target_dir" \
        cargo build --release --manifest-path rust/Cargo.toml -p nakar)
fi

exec "$tests_bin/python3" -I "$root_repo/tests/library/run.py" "$bin"
