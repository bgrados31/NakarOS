#!/usr/bin/env bash
source "$(dirname "$0")/environment.sh"
dbus-run-session -- "${PYTHON_GI:-python3}" gtk.py
