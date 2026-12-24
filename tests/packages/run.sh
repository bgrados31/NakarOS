#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../language.sh"
cd "$(dirname "$0")"; source ../tools.sh; with python3 _7zz p7zip libisoburn gcab binutils
exec python3 run.py
