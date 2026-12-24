#!/usr/bin/env bash
# Comparative tests for `nakar image` (color, portrait, card) against Python.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../language.sh"

root_repo=$(cd "$(dirname "$0")/../.." && pwd)
tests_bin=$(bash "$(git rev-parse --show-toplevel)/tests/support.sh")
export PATH="$tests_bin:$PATH" NAKAR_IMG_CMD="[\"${NAKAR_BIN:?path to the nakar program is missing}\", \"image\"]"
exec "$tests_bin/python3" -I "$root_repo/tests/images/run.py"
