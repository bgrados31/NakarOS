#!/usr/bin/env bash
# All texts go through translation and every language has them complete (docs/languages.md).
set -euo pipefail
cd "$(dirname "$0")"; export NAKAR_BIN="${NAKAR_BIN:-not needed}" ARGUMENTS="${ARGUMENTS-$*}"
source ../tools.sh; with python3
read -ra arguments <<< "$ARGUMENTS"
exec python3 review.py "${arguments[@]}"
