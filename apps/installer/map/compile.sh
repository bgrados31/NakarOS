#!/usr/bin/env bash
# Compiles the shader of the map. Needs qsb (qtshadertools package). Run after changing tide.frag.
cd "$(dirname "$0")" && "${QSB:-qsb}" --glsl "100 es,120,150" -o tide.frag.qsb tide.frag
