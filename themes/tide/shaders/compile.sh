#!/usr/bin/env bash
# Compiles the glass. Needs qsb (qtshadertools package). Run after changing crystal.frag or crystal.vert.
cd "$(dirname "$0")" && for f in crystal.frag crystal.vert; do "${QSB:-qsb}" --glsl "300 es,330" -o "../$f.qsb" "$f" || exit 1; done
