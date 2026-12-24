#!/usr/bin/env bash
# Compiles the tour spotlight shader. Requires qsb (qtshadertools package). Run after changing focus.frag.
cd "$(dirname "$0")" && "${QSB:-qsb}" --glsl "100 es,120,150" -o focus.frag.qsb focus.frag
