#!/usr/bin/env bash
source "$(dirname "${BASH_SOURCE[0]}")/../language.sh"
source "$(dirname "$0")/environment.sh"
dbus-run-session -- python3 improvements.py & improvements=$!
dbus-run-session -- python3 services.py & services=$!
status=0
for pid in "$improvements" "$services"; do wait "$pid" || status=1; done
exit "$status"
