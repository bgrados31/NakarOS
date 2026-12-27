#!/usr/bin/env bash
# Compiles the shader of the scene. Needs qsb (qtshadertools package). Run after changing pearl.frag.
cd "$(dirname "$0")" && "${QSB:-qsb}" --glsl "100 es,120,150" -o pearl.frag.qsb pearl.frag
