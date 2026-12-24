#!/usr/bin/env bash
# Compiles the shaders. Needs qsb (qtshadertools package). Run after changing a .frag.
cd "$(dirname "$0")" && for f in *.frag; do "${QSB:-qsb}" --glsl "100 es,120,150" -o "$f.qsb" "$f" || exit 1; done
