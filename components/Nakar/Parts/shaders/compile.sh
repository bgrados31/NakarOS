#!/usr/bin/env bash
# Compiles the fingerprint, for the components and for the lock screen, which cannot reach them. Needs qsb (qtshadertools package).
cd "$(dirname "$0")" && "${QSB:-qsb}" --glsl "300 es,330" -o ../print.frag.qsb print.frag && cp ../print.frag.qsb ../../../../lock/org.nakar.lock/contents/lockscreen/
