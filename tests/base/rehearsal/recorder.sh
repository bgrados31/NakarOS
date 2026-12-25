#!/usr/bin/env bash
# Acts as `nakar record`: same words and signals, without recording anything. What it was asked stays in ~/recorded.
printf '%s|' "$@" >"$HOME/recorded"
paused=0
trap 'paused=$((1 - paused)); [ $paused = 1 ] && echo "{\"phase\":\"paused\"}" || echo "{\"phase\":\"resumed\"}"' USR1
trap 'echo "{\"phase\":\"saved\",\"path\":\"$HOME/video.mp4\"}"; exit 0' TERM INT
echo "{\"phase\":\"recording\",\"path\":\"$HOME/video.mp4\",\"encoder\":\"software\"}"
while :; do sleep .1; done
