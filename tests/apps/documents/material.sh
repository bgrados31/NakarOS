#!/usr/bin/env bash
# Test documents. Usage: material.sh FOLDER
set -euo pipefail
python3 "$(dirname "$0")/papers.py" "$1"
magick -size 640x420 plasma:tomato-steelblue "$1/foto.png"
