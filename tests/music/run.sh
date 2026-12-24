#!/usr/bin/env bash
# Full tests for the `rust/music` engine (no real audio, no internet).
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../language.sh"
cd "$(dirname "$0")"
source ../tools.sh
with python3 ffmpeg curl dbus
# Ensure GStreamer plugins come from the same nixpkgs as the project (independent of the computer environment)
export GST_PLUGIN_SYSTEM_PATH_1_0
GST_PLUGIN_SYSTEM_PATH_1_0=$(nix eval --raw --impure --expr '
  let pkgs = (builtins.getFlake (toString ../..)).inputs.nixpkgs.legacyPackages.x86_64-linux;
  in pkgs.lib.makeSearchPath "lib/gstreamer-1.0" (with pkgs.gst_all_1; [
    gstreamer.out gst-plugins-base gst-plugins-good gst-plugins-bad gst-plugins-ugly
  ])
')
export NAKAR_MUSIC_SINK=fakesink
export PULSE_SERVER=unix:/nonexistent
export PIPEWIRE_REMOTE=/nonexistent
export DBUS_SYSTEM_BUS_ADDRESS=unix:path=/nonexistent
python3 run.py
