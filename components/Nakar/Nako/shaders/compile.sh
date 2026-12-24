#!/usr/bin/env bash
# Compiles Nako's shaders: body, symbols, props, beach, and letter paper. Needs qsb (qtshadertools package). Run after changing any file here.
cd "$(dirname "$0")" && for f in crab.frag crab.vert symbol.frag shine.frag sand.frag prop.frag wave.frag treasure.frag beach.frag paper.frag; do "${QSB:-qsb}" --glsl "300 es,330" -o "../$f.qsb" "$f" || exit 1; done
