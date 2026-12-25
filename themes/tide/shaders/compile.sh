#!/usr/bin/env bash
# Compiles the glass and the nacre. Needs qsb (qtshadertools package). Run after changing any of them.
cd "$(dirname "$0")" && for f in crystal.frag crystal.vert nacre.frag lens.frag; do "${QSB:-qsb}" --glsl "300 es,330" -o "../$f.qsb" "$f" || exit 1; done
