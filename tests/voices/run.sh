#!/usr/bin/env bash
# Who talks in a call, with a PipeWire of its own: an app that listens and plays, noises made up here, and no real card or microphone.
set -euo pipefail
cd "$(git -C "$(dirname "$0")" rev-parse --show-toplevel)"
work=$(mktemp -d /tmp/nakar-voices.XXXX); trap 'rm -rf "$work"' EXIT
mkdir -p "$work"/{run,config,shell}; chmod 700 "$work/run"
cp -r base/. "$work/shell/"; cp tests/voices/shell.qml "$work/shell/shell.qml"
systemd-run --user --wait --pipe --collect --quiet -p RuntimeMaxSec=60 -p TimeoutStopSec=3 env -i LANG="$LANG" PATH="$PATH" HOME="$work" \
    XDG_RUNTIME_DIR="$work/run" PIPEWIRE_RUNTIME_DIR="$work/run" XDG_CONFIG_HOME="$work/config" QT_QPA_PLATFORM=offscreen QML2_IMPORT_PATH="$PWD/components:/run/current-system/sw/lib/qt-6/qml" \
    dbus-run-session -- bash -s <<'SESSION'
until_() { for ((i=0;i<60;i++)); do "$@" >/dev/null 2>&1 && return; sleep .1; done; return 1; }
pipewire >"$HOME/pw.log" 2>&1 & until_ test -S "$XDG_RUNTIME_DIR/pipewire-0"
wireplumber -p policy >"$HOME/wp.log" 2>&1 &            # only links: it does not look for real devices
pipewire-pulse >"$HOME/pulse.log" 2>&1 & until_ pactl info
pactl load-module module-null-sink sink_name=out >/dev/null; pactl load-module module-null-sink sink_name=mouth >/dev/null; pactl load-module module-remap-source master=mouth.monitor source_name=mic >/dev/null
pactl set-default-sink out; pactl set-default-source mic
# Bursts as loud as speech, or a murmur as quiet as a room
python3 - "$HOME" <<'P'
import math, random, struct, sys, wave
for name, loud in ("voice", .4), ("room", .0006):
    with wave.open(f"{sys.argv[1]}/{name}.wav", "wb") as w:
        w.setnchannels(2); w.setsampwidth(2); w.setframerate(48000)
        w.writeframes(b"".join(struct.pack("<hh", v, v) for v in (int(32767 * loud * random.uniform(-1, 1)) for _ in range(48000 * 4))))
P
quickshell -p "$HOME/shell/shell.qml" >"$HOME/qs.log" 2>&1 & ipc() { quickshell ipc -p "$HOME/shell/shell.qml" call voices "$@"; }
until_ ipc status
fails=0; check() { local s; for ((i=0;i<25;i++)); do s=$(ipc status); [[ $s =~ $2 ]] && { echo "✔ $1"; return; }; sleep .1; done; echo "✘ $1: $s"; fails=1; }
speak() { pw-cat -p --target "$1" -P "{ application.name = \"$2\" }" "$HOME/$3.wav" & said=$!; }
quiet() { kill $said 2>/dev/null; wait $said 2>/dev/null; }
speak mouth Test voice; ipc watch true; sleep .6; check "nobody is listened to while no app uses the microphone" '"apps":\[\],"mine":false'
pw-cat -r --target mic -P '{ application.name = "Call" }' "$HOME/call.wav" & check "an app opens the microphone, and you talk" '"apps":\["Call"\],"mine":true,"others":\[\]'
quiet; check "you stop" '"mine":false'
speak mouth Test room; sleep 1; check "the murmur of a room is not a voice" '"mine":false'; quiet
speak out Call voice; check "somebody talks in the call" '"mine":false,"others":\["Call"\]'; quiet; check "and stops" '"others":\[\]'
speak out Player voice; sleep 1; check "another app that sounds is not the call" '"others":\[\]'; quiet
ipc mute; speak mouth Test voice; sleep 1; check "muted, you are not heard" '"mine":false'; ipc mute; check "with the sound back, you are" '"mine":true'
ipc watch false; check "nobody looks: it stops listening" '"apps":\["Call"\],"mine":false'
[[ $fails == 0 ]] || { sed 's/\x1b\[[0-9;]*m//g' "$HOME/qs.log" | tail -15; pw-cli ls Node | grep -E "node.name|application.name" | head -20; }
exit $fails
SESSION
